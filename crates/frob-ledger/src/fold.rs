//! Folding a ticket's events into its state: the integrity invariant.
//!
//! `fold(events) == frontmatter` is checked by `doctor` and rule `TICK001`.
//! Events are applied in (ULID time, `at`, id) order; a `field` or
//! `transition` event whose recorded previous value disagrees with the state
//! it meets is applied anyway (last writer in fold order wins) and reported
//! as a [`Conflict`], never silently picked.

use crate::error::{LedgerError, Result};
use crate::event::{
    CreateData, Event, EventBody, FieldChange, LinkData, TransitionData, sort_events,
};
use crate::id::{EventId, TicketId};
use crate::model::{Acceptance, Category, Frontmatter, LinkOp, Ticket, normalize_body};
use crate::schema::{get_field, set_acceptance, set_field};

/// A concurrent pair of changes that disagree about the previous value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conflict {
    /// The event whose recorded `old` or `from` did not match.
    pub event: EventId,
    /// The field (or `category`) involved.
    pub field: String,
    /// What the event said the previous value was.
    pub expected: Option<String>,
    /// What the fold had at that point.
    pub found: Option<String>,
}

/// The result of a fold.
#[derive(Debug, Clone, PartialEq)]
pub struct Folded {
    /// The ticket state.
    pub ticket: Ticket,
    /// Conflicting concurrent changes, in fold order.
    pub conflicts: Vec<Conflict>,
}

fn initial(id: TicketId, at: crate::model::Stamp, actor: &str, c: &CreateData) -> Ticket {
    let mut links = c.links.clone();
    links.sort();
    links.dedup();
    Ticket {
        front: Frontmatter {
            id,
            title: c.title.clone(),
            ty: c.ty,
            flavour: c.flavour.clone(),
            category: c.category,
            outcome: None,
            priority: c.priority,
            class: c.class,
            due: c.due,
            points: c.points,
            claim_idle_days: None,
            parent: c.parent,
            reporter: actor.to_owned(),
            assignee: c.assignee.clone(),
            created: at,
            updated: at,
            persona: c.persona.clone(),
            capability: c.capability.clone(),
            outcome_text: c.outcome_text.clone(),
            idempotency_key: c.idempotency_key.clone(),
            aliases: c.aliases.clone(),
            implements: c.implements.clone(),
            labels: c.labels.clone(),
            scope: c.scope.clone(),
            links,
            acceptance: c
                .acceptance
                .iter()
                .map(|text| Acceptance {
                    text: text.clone(),
                    bound: false,
                })
                .collect(),
        },
        body: normalize_body(&c.body),
    }
}

fn show(v: Option<&toml::Value>) -> Option<String> {
    v.map(ToString::to_string)
}

fn apply_field(
    id: TicketId,
    t: &mut Ticket,
    ev: &Event,
    c: &FieldChange,
    out: &mut Vec<Conflict>,
) -> Result<()> {
    let current = get_field(t, &c.field);
    if c.old.is_some() || current.is_some() {
        let same = match (&c.old, &current) {
            (Some(a), Some(b)) => a == b,
            (None, None) => true,
            _ => false,
        };
        if !same {
            tracing::debug!(ticket = %id, field = %c.field, event = %ev.id, "concurrent field conflict");
            out.push(Conflict {
                event: ev.id,
                field: c.field.clone(),
                expected: show(c.old.as_ref()),
                found: show(current.as_ref()),
            });
        }
    }
    let applied = if c.field == "acceptance" {
        set_acceptance(t, c.new.as_ref())
    } else {
        set_field(t, &c.field, c.new.as_ref())
    };
    applied.map_err(|m| LedgerError::fold(id, format!("event {}: {m}", ev.id)))
}

/// Where criteria numbered under the list as it stood at event `since` sit now.
///
/// Evidence events are immutable and record `accepts` as 1-based positions in
/// the acceptance list at write time. Every later `acceptance` field event
/// carries a `moved` map, so composing those maps in fold order gives each
/// recorded position's current one, or `None` when that criterion was removed
/// (or a later event has no map, which can only lose track of it).
pub fn remap_accepts(events: &[Event], since: EventId, accepts: &[usize]) -> Vec<Option<usize>> {
    let mut ordered: Vec<&Event> = events.iter().collect();
    ordered.sort_by_key(|e| e.order_key());
    let later = ordered
        .iter()
        .position(|e| e.id == since)
        .map_or(&[][..], |i| &ordered[i + 1..]);
    remap_through(later, accepts)
}

/// `accepts` carried through the `acceptance` field events of `later`, already in fold order.
fn remap_through(later: &[&Event], accepts: &[usize]) -> Vec<Option<usize>> {
    let mut now: Vec<Option<usize>> = accepts.iter().map(|n| Some(*n)).collect();
    for ev in later {
        let EventBody::Field(c) = &ev.body else {
            continue;
        };
        if c.field != "acceptance" {
            continue;
        }
        for slot in &mut now {
            *slot = slot.and_then(|n| match c.moved.as_deref() {
                Some(map) => map.get(n.wrapping_sub(1)).copied().filter(|m| *m != 0),
                None => None,
            });
        }
        if now.iter().all(Option::is_none) {
            break;
        }
    }
    now
}

/// Whether an evidence record counts as a pass: measured and not a failing run.
///
/// `status` must be `measured` and `passed` must not be `false`; a file-provider
/// record has no `passed` and counts when measured, as the close guard reads it.
// frob:ticket 01M93FY1V1FBRAKSNANYRQ4BT2
pub fn evidence_passes(data: &crate::event::EvidenceData) -> bool {
    let measured = data.record.get("status").and_then(toml::Value::as_str) == Some("measured");
    let failed = data.record.get("passed").and_then(toml::Value::as_bool) == Some(false);
    measured && !failed && !is_forged_attestation(&data.record)
}

// frob:ticket 01M93FY1V1FBRAKSNANYRQ4BT2
/// True when a record names the attestation provider but holds no attestation table: `attest` always writes one, so such an event was forged.
fn is_forged_attestation(record: &toml::Table) -> bool {
    let is_attestation =
        record.get("provider").and_then(toml::Value::as_str) == Some("attestation");
    is_attestation && !record.get("attestation").is_some_and(toml::Value::is_table)
}

// frob:ticket 01MAMTBJY0NAWRXJKN6Y06DS7C
/// True when the record is a test run's: not an attestation, `commit` or `file` record, and it executed a test.
fn is_measured_class(record: &toml::Table) -> bool {
    let provider = record.get("provider").and_then(toml::Value::as_str);
    let ran = record
        .get("test_count")
        .and_then(toml::Value::as_integer)
        .map_or_else(
            || {
                record
                    .get("tests")
                    .and_then(toml::Value::as_array)
                    .is_some_and(|t| !t.is_empty())
            },
            |n| n > 0,
        );
    !matches!(provider, Some("attestation" | "commit" | "file")) && ran
}

// frob:ticket 01MAMTBJY0NAWRXJKN6Y06DS7C
/// Rule M5: the new `(bound, failing_measured)` of a criterion after one record; a landed or attested record never overrides a failing measured one, only a measured pass does.
fn next_binding(prev: Option<(bool, bool)>, data: &crate::event::EvidenceData) -> (bool, bool) {
    let passes = evidence_passes(data);
    let measured = is_measured_class(&data.record);
    let failed = data.record.get("passed").and_then(toml::Value::as_bool) == Some(false);
    let status_ok = data.record.get("status").and_then(toml::Value::as_str) == Some("measured");
    if measured && status_ok && failed {
        return (false, true);
    }
    if prev.is_some_and(|p| p.1) && !(measured && passes) {
        return (false, true);
    }
    (passes, false)
}

/// Set each criterion's `bound` from the evidence offered for it, through the remap.
///
/// Rule: an evidence event offered for criterion N when it was written counts
/// for whatever N became after later acceptance edits, and for nothing when N
/// was removed. The newest record for a criterion in fold order decides,
/// whatever its provider or reference: it binds only when it is measured and
/// passed, so a later failing or unmeasured record unbinds an earlier pass. Rule M5 is the one exception: a failing measured record stays until a measured pass, so a later `commit`, `file` or attestation record cannot rebind it.
fn bind_acceptance(t: &mut Ticket, events: &[Event]) {
    let mut ordered: Vec<&Event> = events.iter().collect();
    ordered.sort_by_key(|e| e.order_key());
    // frob:ticket 01M8M95BCV3XBEZPT3VBH3Q33S
    // The newest record for a criterion decides, whatever its provider or reference.
    let mut latest: std::collections::BTreeMap<usize, (bool, bool)> =
        std::collections::BTreeMap::new();
    // frob:ticket 01M915H6S7V0YZ9C9Y0ASNFYG9
    // Only acceptance edits move positions: collect them once, with where they sit in fold order,
    // so an evidence event walks the edits after it and not every event after it.
    let edits: Vec<(usize, &Event)> = ordered
        .iter()
        .enumerate()
        .filter(|(_, e)| matches!(&e.body, EventBody::Field(c) if c.field == "acceptance"))
        .map(|(i, e)| (i, *e))
        .collect();
    let edit_events: Vec<&Event> = edits.iter().map(|(_, e)| *e).collect();
    for (i, ev) in ordered.iter().enumerate() {
        let EventBody::Evidence(data) = &ev.body else {
            continue;
        };
        let first_later = edits.partition_point(|(at, _)| *at <= i);
        let mut accepts = data.accepts.clone();
        accepts.sort_unstable();
        accepts.dedup();
        for now in remap_through(&edit_events[first_later..], &accepts)
            .into_iter()
            .flatten()
        {
            let next = next_binding(latest.get(&now).copied(), data);
            latest.insert(now, next);
        }
    }
    for (i, a) in t.front.acceptance.iter_mut().enumerate() {
        a.bound = latest.get(&(i + 1)).is_some_and(|b| b.0);
    }
}

fn apply_transition(
    id: TicketId,
    t: &mut Ticket,
    ev: &Event,
    c: &TransitionData,
    out: &mut Vec<Conflict>,
) -> Result<()> {
    let fm = &mut t.front;
    if fm.category != c.from {
        out.push(Conflict {
            event: ev.id,
            field: "category".to_owned(),
            expected: Some(c.from.to_string()),
            found: Some(fm.category.to_string()),
        });
    }
    match (c.to, c.outcome) {
        (Category::Done, Some(o)) => fm.outcome = Some(o),
        (Category::Done, None) => {
            return Err(LedgerError::fold(
                id,
                format!("event {}: transition to done has no outcome", ev.id),
            ));
        }
        (_, None) => fm.outcome = None,
        (_, Some(_)) => {
            return Err(LedgerError::fold(
                id,
                format!(
                    "event {}: outcome given for a non-terminal transition",
                    ev.id
                ),
            ));
        }
    }
    fm.category = c.to;
    Ok(())
}

fn apply_link(t: &mut Ticket, c: &LinkData) {
    let link = crate::model::Link {
        kind: c.link,
        target: c.target,
    };
    let links = &mut t.front.links;
    match c.op {
        // The list starts sorted and deduplicated and stays so; a search keeps a long run of
        // link events from rescanning and re-sorting it each time.
        LinkOp::Add => {
            if let Err(at) = links.binary_search(&link) {
                links.insert(at, link);
            }
        }
        LinkOp::Remove => {
            if let Ok(at) = links.binary_search(&link) {
                links.remove(at);
            }
        }
    }
}

/// Fold `events` (any order) into the state of ticket `id`.
///
/// # Errors
///
/// [`LedgerError::Fold`] when there is no `create` event or more than one,
/// when a field event names an unknown or unsettable field or carries a bad
/// value, or when a transition breaks the outcome rule.
pub fn fold(id: TicketId, events: &[Event]) -> Result<Folded> {
    let mut ordered: Vec<&Event> = events.iter().collect();
    ordered.sort_by_key(|e| e.order_key());
    let mut iter = ordered.into_iter();
    let first = iter
        .next()
        .ok_or_else(|| LedgerError::fold(id, "no events"))?;
    let EventBody::Create(create) = &first.body else {
        return Err(LedgerError::fold(
            id,
            format!(
                "the first event {} is `{}`, not `create`",
                first.id, first.kind
            ),
        ));
    };
    let mut ticket = initial(id, first.at, &first.actor, create);
    let mut conflicts = Vec::new();
    let mut last = first.at;
    // frob:ticket 01M915H6S7V0YZ9C9Y0ASNFYG9
    let mut aliases: std::collections::BTreeSet<String> =
        ticket.front.aliases.iter().cloned().collect();
    for ev in iter {
        match &ev.body {
            EventBody::Create(_) => {
                return Err(LedgerError::fold(
                    id,
                    format!("event {} is a second `create`", ev.id),
                ));
            }
            EventBody::Field(c) => {
                apply_field(id, &mut ticket, ev, c, &mut conflicts)?;
                if c.field == "aliases" {
                    aliases = ticket.front.aliases.iter().cloned().collect();
                }
            }
            EventBody::Transition(c) => apply_transition(id, &mut ticket, ev, c, &mut conflicts)?,
            EventBody::Link(c) => apply_link(&mut ticket, c),
            EventBody::AddAlias(c) => {
                if aliases.insert(c.alias.clone()) {
                    ticket.front.aliases.push(c.alias.clone());
                }
            }
            // frob:ticket 01M41RHBJ03PGD6JY0J6JTAH9Q
            // A scrub is a repair, not a change to the ticket: it must not move `updated`.
            EventBody::Scrub(_) => continue,
            EventBody::Comment(_)
            | EventBody::Exception(_)
            | EventBody::EvidenceBypass(_)
            | EventBody::ChangelogExempt(_)
            | EventBody::LandExempt(_)
            | EventBody::Land(_)
            | EventBody::Lease(_)
            | EventBody::Usage(_)
            | EventBody::Triage(_)
            // Proposals are read by `crate::proposal`, never folded into the ticket.
            | EventBody::Proposal(_)
            | EventBody::ProposalSuperseded(_)
            | EventBody::ProposalAccepted(_)
            | EventBody::ProposalDeclined(_)
            | EventBody::ProposalExpired(_)
            | EventBody::Other
            // Evidence binds once at the end, through the acceptance remap.
            | EventBody::Evidence(_) => {}
        }
        last = ev.at;
    }
    bind_acceptance(&mut ticket, events);
    ticket.front.updated = last;
    tracing::debug!(ticket = %id, events = events.len(), conflicts = conflicts.len(), "folded");
    Ok(Folded { ticket, conflicts })
}

/// Sort a copy of `events` into fold order (a convenience for callers that list them).
pub fn ordered(events: &[Event]) -> Vec<Event> {
    let mut v = events.to_vec();
    sort_events(&mut v);
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn evidence_of(text: &str) -> crate::event::EvidenceData {
        crate::event::EvidenceData {
            accepts: vec![1],
            record: text.parse().expect("table"),
        }
    }

    // frob:ticket 01M93FY1V1FBRAKSNANYRQ4BT2
    // frob:tests crates/frob-ledger/src/fold.rs::evidence_passes
    #[test]
    fn an_attestation_provider_record_without_its_block_does_not_pass() {
        let forged = evidence_of(
            "provider = \"attestation\"
status = \"measured\"
passed = true
",
        );
        assert!(!evidence_passes(&forged));
    }

    // frob:ticket 01MAMTBJY0NAWRXJKN6Y06DS7C
    // frob:tests crates/frob-ledger/src/fold.rs::next_binding
    #[test]
    fn a_commit_pass_never_overrides_a_failing_measured_record() {
        let fail = evidence_of(
            "provider = \"nextest\"\nstatus = \"measured\"\npassed = false\ntest_count = 3\n",
        );
        let commit = evidence_of("provider = \"commit\"\nstatus = \"measured\"\npassed = true\n");
        let pass = evidence_of(
            "provider = \"nextest\"\nstatus = \"measured\"\npassed = true\ntest_count = 3\n",
        );
        let failed = next_binding(None, &fail);
        assert_eq!(failed, (false, true));
        let held = next_binding(Some(failed), &commit);
        assert_eq!(held, (false, true));
        assert_eq!(next_binding(Some(held), &pass), (true, false));
        assert_eq!(next_binding(None, &commit), (true, false));
    }

    // frob:ticket 01M93FY1V1FBRAKSNANYRQ4BT2
    // frob:tests crates/frob-ledger/src/fold.rs::evidence_passes
    #[test]
    fn an_attestation_provider_record_with_its_block_passes() {
        let real = evidence_of(
            "provider = \"attestation\"
status = \"measured\"
passed = true
[attestation]
by = \"a@b.c\"
statement = \"s\"
",
        );
        assert!(evidence_passes(&real));
    }
    use crate::event::{CommentData, FieldChange};
    use crate::model::{CommentSubtype, Outcome, Priority, TicketType};

    fn create_event(actor: &str) -> Event {
        Event::new(
            gob_time::Stamp::from_unix(1_800_000_000),
            actor,
            EventBody::Create(Box::new(CreateData {
                title: "T".into(),
                ty: TicketType::Task,
                category: Category::Todo,
                priority: Priority::Medium,
                class: crate::model::Class::Standard,
                due: None,
                flavour: None,
                points: None,
                parent: None,
                assignee: None,
                persona: None,
                capability: None,
                outcome_text: None,
                idempotency_key: None,
                aliases: vec![],
                implements: vec![],
                labels: vec![],
                scope: vec![],
                acceptance: vec!["a".into()],
                body: "hello".into(),
                links: vec![],
            })),
        )
    }

    fn set(field: &str, old: Option<&str>, new: &str) -> Event {
        Event::new(
            gob_time::Stamp::from_unix(1_800_000_000),
            "a",
            EventBody::Field(FieldChange {
                field: field.into(),
                old: old.map(|s| toml::Value::String(s.into())),
                new: Some(toml::Value::String(new.into())),
                reason: None,
                moved: None,
            }),
        )
    }

    fn link_event(op: crate::model::LinkOp, target: TicketId) -> Event {
        Event::new(
            gob_time::Stamp::from_unix(1_800_000_000),
            "a",
            EventBody::Link(LinkData {
                op,
                link: crate::model::LinkKind::Blocks,
                target,
            }),
        )
    }

    fn alias_event(alias: &str) -> Event {
        Event::new(
            gob_time::Stamp::from_unix(1_800_000_000),
            "a",
            EventBody::AddAlias(crate::event::AliasData {
                alias: alias.into(),
            }),
        )
    }

    // frob:ticket 01M915H6S7V0YZ9C9Y0ASNFYG9
    #[test]
    fn links_and_aliases_stay_sorted_and_unique_through_a_long_run_of_events() {
        use crate::model::LinkOp::{Add, Remove};
        let id = TicketId::mint();
        let targets: Vec<TicketId> = (0..50).map(|_| TicketId::mint()).collect();
        let mut evs = vec![create_event("logan")];
        for t in targets.iter().rev().chain(targets.iter()) {
            evs.push(link_event(Add, *t));
            evs.push(alias_event("K-1"));
        }
        evs.push(link_event(Remove, targets[7]));
        evs.push(link_event(Remove, targets[7]));
        let ticket = fold(id, &evs).expect("fold").ticket;
        let mut want: Vec<TicketId> = targets.clone();
        want.retain(|t| *t != targets[7]);
        let got: Vec<TicketId> = ticket.front.links.iter().map(|l| l.target).collect();
        assert_eq!(got, want);
        assert_eq!(ticket.front.aliases, vec!["K-1".to_owned()]);
    }

    #[test]
    fn fold_applies_creation_fields_and_transitions() {
        let id = TicketId::mint();
        let evs = vec![
            create_event("logan"),
            set("title", Some("T"), "Renamed"),
            Event::new(
                gob_time::Stamp::from_unix(1_800_000_000),
                "a",
                EventBody::Comment(CommentData {
                    subtype: CommentSubtype::Note,
                    body: "n".into(),
                }),
            ),
            Event::new(
                gob_time::Stamp::from_unix(1_800_000_000),
                "a",
                EventBody::Transition(TransitionData {
                    from: Category::Todo,
                    to: Category::Done,
                    outcome: Some(Outcome::Fixed),
                    reason: None,
                }),
            ),
        ];
        let f = fold(id, &evs).expect("fold");
        assert_eq!(f.ticket.front.title, "Renamed");
        assert_eq!(f.ticket.front.category, Category::Done);
        assert_eq!(f.ticket.front.outcome, Some(Outcome::Fixed));
        assert_eq!(f.ticket.front.reporter, "logan");
        assert_eq!(f.ticket.body, "hello");
        assert!(f.conflicts.is_empty());
        // Input order does not matter.
        let mut rev = evs.clone();
        rev.reverse();
        assert_eq!(fold(id, &rev).expect("fold").ticket, f.ticket);
    }

    #[test]
    fn concurrent_field_changes_are_reported() {
        let id = TicketId::mint();
        let evs = vec![
            create_event("a"),
            set("title", Some("T"), "Left"),
            set("title", Some("T"), "Right"),
        ];
        let f = fold(id, &evs).expect("fold");
        assert_eq!(f.ticket.front.title, "Right");
        assert_eq!(f.conflicts.len(), 1);
        assert_eq!(f.conflicts[0].field, "title");
    }

    #[test]
    fn missing_or_duplicate_create_is_an_error() {
        let id = TicketId::mint();
        assert!(fold(id, &[]).is_err());
        assert!(fold(id, &[set("title", None, "x")]).is_err());
        assert!(fold(id, &[create_event("a"), create_event("a")]).is_err());
    }

    #[test]
    fn bad_field_is_an_error() {
        let id = TicketId::mint();
        let evs = vec![create_event("a"), set("category", None, "done")];
        assert!(fold(id, &evs).is_err());
        let evs = vec![create_event("a"), set("nope", None, "x")];
        assert!(fold(id, &evs).is_err());
    }

    fn texts(items: &[&str]) -> toml::Value {
        toml::Value::Array(
            items
                .iter()
                .map(|t| toml::Value::String((*t).into()))
                .collect(),
        )
    }

    fn acceptance_edit(old: &[&str], new: &[&str], moved: &[usize]) -> Event {
        Event::new(
            gob_time::Stamp::from_unix(1_800_000_000),
            "a",
            EventBody::Field(FieldChange {
                field: "acceptance".into(),
                old: Some(texts(old)),
                new: Some(texts(new)),
                reason: None,
                moved: Some(moved.to_vec()),
            }),
        )
    }

    // frob:ticket 01M4055D28TPGSJW71D09P2DKX
    #[test]
    fn acceptance_events_fold_and_remap_recorded_positions() {
        let id = TicketId::mint();
        let create = create_event("a");
        let evidence = Event::new(
            gob_time::Stamp::from_unix(1_800_000_000),
            "a",
            EventBody::Other,
        );
        let first = acceptance_edit(&["a"], &["a", "b, c"], &[1]);
        let later = Event::new(
            gob_time::Stamp::from_unix(1_800_000_000),
            "a",
            EventBody::Other,
        );
        let second = acceptance_edit(&["a", "b, c"], &["b, c"], &[0, 1]);
        let evs = vec![create, evidence.clone(), first, later.clone(), second];
        let f = fold(id, &evs).expect("fold");
        assert!(f.conflicts.is_empty(), "{:?}", f.conflicts);
        let left: Vec<_> = f
            .ticket
            .front
            .acceptance
            .iter()
            .map(|a| a.text.as_str())
            .collect();
        assert_eq!(left, ["b, c"]);
        // Recorded before both edits: "a" (1) was removed by the second.
        assert_eq!(remap_accepts(&evs, evidence.id, &[1]), [None]);
        // Recorded between them: "b, c" (2) is now the first criterion, "a" (1) is gone.
        assert_eq!(remap_accepts(&evs, later.id, &[1, 2]), [None, Some(1)]);
    }
}
