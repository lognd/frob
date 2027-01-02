//! Class `flow` approval of outage claims (language-v2 L12; l9-l12.md D5, D20, D21).
//!
//! A `survives` claim is a constraint. Weakening it needs a live approval of class `flow`, tier
//! `review`, on the one review path of [`crate::flow_approval`]: widening an `all but` list, taking
//! a node out of a plain `survives` list, changing the form, or deleting the claim. Adding a claim or
//! narrowing one needs nothing.
//!
//! The subject is `claim:NAME`, the fingerprint `survives=SET;all_but=SET`, compared textually
//! against the model at the base ref. An unapproved edit is judged with the **base** claim: a
//! widened list keeps its base list and a deleted claim stays in force. The claim's text names the
//! reason, so every finding of it says what to run.
//!
//! A `where` claim (claim-compaction.md Q6) has the same subject and one more facet: its member set.
//! A member **removed** by an edit (an attribute changed or deleted, the operator or key changed, the
//! claim deleted) is a weakening and needs the same approval; the fingerprint is `members=` and the sorted
//! members now. Adding members needs nothing. An unapproved removal puts the removed members back into
//! the model.

// frob:ticket 01MA79RCS13FD7WCKEPH8YKKX2

use std::collections::{BTreeMap, BTreeSet};

use crate::eval::Output;
use crate::flow_approval::{Judge, Kind, Pending, row_live};
use crate::model::{Entity, Model, SurvivesClaim};
use crate::types::Reason;
use gob_rules::Severity;

/// The subject prefix of a claim.
pub const PREFIX: &str = "claim:";

/// True when `subject` names a claim, not a flow.
#[must_use]
pub fn is_claim(subject: &str) -> bool {
    subject.starts_with(PREFIX)
}

/// What a claim promises: its form and its written units.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Facets {
    all_but: bool,
    units: BTreeSet<String>,
}

impl Facets {
    fn of(c: &SurvivesClaim) -> Self {
        Self {
            all_but: c.all_but,
            units: c.units.iter().map(|(w, _)| w.trim().to_owned()).collect(),
        }
    }

    /// `survives=SET;all_but=SET`: the list sits under the key of its form.
    fn fingerprint(&self) -> String {
        let list = self.units.iter().cloned().collect::<Vec<_>>().join("|");
        if self.all_but {
            format!("survives=;all_but={list}")
        } else {
            format!("survives={list};all_but=")
        }
    }

    /// True when `self` promises less than `base`: a longer `all but` list, a shorter `survives`
    /// list, or another form.
    fn widens(&self, base: &Self) -> bool {
        if self.all_but != base.all_but {
            return true;
        }
        if self.all_but {
            !self.units.is_subset(&base.units)
        } else {
            !base.units.is_subset(&self.units)
        }
    }
}

fn subject_of(e: &Entity) -> Option<String> {
    e.survives.as_ref()?;
    Some(format!(
        "{PREFIX}{}",
        e.anchor.strip_prefix("claim/").unwrap_or(&e.anchor)
    ))
}

fn claims(model: &Model) -> BTreeMap<String, &Entity> {
    model
        .entities
        .values()
        .filter_map(|e| Some((subject_of(e)?, e)))
        .collect()
}

fn facets_of(e: &Entity) -> Option<Facets> {
    e.survives.as_ref().map(Facets::of)
}

/// The claim subjects of `model` that weaken `base` (`None`: no base, nothing to weaken) and have
/// no live row in `rows`.
// frob:ticket 01MA79RCS13FD7WCKEPH8YKKX2
#[must_use]
pub fn pending(
    model: &Model,
    base: Option<&Model>,
    rows: &[gob_lock::ApprovalEntry],
    j: &Judge,
) -> Vec<Pending> {
    let Some(base) = base else {
        return Vec::new();
    };
    let (now, then) = (claims(model), claims(base));
    let mut out = member_pending(model, base, rows, j);
    for (subject, was) in &then {
        let (Some(old), now_claim) = (facets_of(was), now.get(subject)) else {
            continue;
        };
        let (fingerprint, entity) = match now_claim.and_then(|e| facets_of(e).map(|f| (f, e))) {
            Some((f, _)) if !f.widens(&old) => continue,
            Some((f, e)) => (f.fingerprint(), *e),
            None => ("deleted".to_owned(), *was),
        };
        if rows.iter().any(|r| row_live(r, subject, &fingerprint, j)) {
            continue;
        }
        out.push(Pending {
            subject: subject.clone(),
            fingerprint,
            base: Some(old.fingerprint()),
            kind: Kind::Widened,
            flows: vec![entity.anchor.clone()],
            site: (entity.file.clone(), (entity.span.start, entity.span.end)),
        });
    }
    out
}

/// Judge every pending claim with its base: a widened claim keeps its base list, a deleted one is put
/// back. The claim text says why.
// frob:ticket 01MA79RCS13FD7WCKEPH8YKKX2
pub fn apply(model: &mut Model, base: Option<&Model>, pending: &[Pending]) {
    let Some(base) = base else { return };
    restore_members(model, base, pending);
    for p in pending.iter().filter(|p| is_claim(&p.subject)) {
        let Some(was) = claims(base).remove(&p.subject).cloned() else {
            continue;
        };
        // the claim stays where the head file has it; only what it promises is the base's
        let mut e = model
            .entities
            .get(&was.anchor)
            .cloned()
            .unwrap_or_else(|| was.clone());
        e.survives = was.survives.map(|mut c| {
            c.text = format!(
                "{} (the edit of this claim is unapproved, so the base claim stands: needs class flow, tier review; run `grimble approve flows`)",
                c.text
            );
            c
        });
        tracing::info!(subject = %p.subject, "claim edit is unapproved; judged with the base claim");
        model.entities.insert(e.anchor.clone(), e);
    }
}

/// The members of every `where` claim of `model`: subject to member anchor to entity.
fn member_sets(model: &Model) -> BTreeMap<String, BTreeMap<String, &Entity>> {
    let mut out: BTreeMap<String, BTreeMap<String, &Entity>> = BTreeMap::new();
    for (anchor, e) in &model.entities {
        if let Some(parent) = grimble_model::member_parent(anchor)
            && !anchor.contains('|')
        {
            let name = parent.strip_prefix("claim/").unwrap_or(parent);
            out.entry(format!("{PREFIX}{name}"))
                .or_default()
                .insert(anchor.clone(), e);
        }
    }
    out
}

/// `members=` and the sorted member anchors: what a `where` claim promises.
// frob:ticket 01MB9EGJ5QRTKTMDTMV0WG9WKN
fn members_fingerprint<'a>(anchors: impl Iterator<Item = &'a String>) -> String {
    let list = anchors.cloned().collect::<Vec<_>>().join("|");
    format!("members={list}")
}

/// The members of `then` that `now` lacks, in order: the weakening of an edit (claim-compaction.md Q6).
// frob:ticket 01MB9EGJ5QRTKTMDTMV0WG9WKN
fn removed<'a>(
    then: &'a BTreeMap<String, &'a Entity>,
    now: Option<&BTreeMap<String, &Entity>>,
) -> Vec<&'a String> {
    then.keys()
        .filter(|a| now.is_none_or(|n| !n.contains_key(*a)))
        .collect()
}

/// The `where` claims of `model` that lost members against `base` and have no live approval row.
// frob:ticket 01MB9EGJ5QRTKTMDTMV0WG9WKN
fn member_pending(
    model: &Model,
    base: &Model,
    rows: &[gob_lock::ApprovalEntry],
    j: &Judge,
) -> Vec<Pending> {
    let (now, then) = (member_sets(model), member_sets(base));
    let mut out = Vec::new();
    for (subject, was) in &then {
        let here = now.get(subject);
        let gone = removed(was, here);
        if gone.is_empty() {
            continue;
        }
        let fingerprint = members_fingerprint(here.into_iter().flat_map(BTreeMap::keys));
        if rows.iter().any(|r| row_live(r, subject, &fingerprint, j)) {
            continue;
        }
        let site = here.unwrap_or(was).values().next().map_or_else(
            || (String::new(), (0, 0)),
            |e| (e.file.clone(), (e.span.start, e.span.end)),
        );
        out.push(Pending {
            subject: subject.clone(),
            fingerprint,
            base: Some(members_fingerprint(was.keys())),
            kind: Kind::Widened,
            flows: gone.into_iter().cloned().collect(),
            site,
        });
    }
    out
}

/// Put the members an unapproved edit removed back into `model`, so they stay in force.
// frob:ticket 01MB9EGJ5QRTKTMDTMV0WG9WKN
fn restore_members(model: &mut Model, base: &Model, pending: &[Pending]) {
    let then = member_sets(base);
    for p in pending.iter().filter(|p| is_claim(&p.subject)) {
        let Some(was) = then.get(&p.subject) else {
            continue;
        };
        for anchor in &p.flows {
            if let Some(e) = was.get(anchor) {
                tracing::info!(%anchor, "member removal is unapproved; the base member stays");
                model.entities.insert(anchor.clone(), (*e).clone());
            }
        }
    }
}

/// The `(X, Y)` nodes of a member anchor `claim/C[X, Y]`.
fn member_ends(anchor: &str) -> Option<(String, String)> {
    let inner = anchor.strip_suffix(']')?.rsplit_once('[')?.1;
    let (x, y) = inner.split_once(", ")?;
    Some((x.to_owned(), y.to_owned()))
}

/// A removed member and what the declared flows say of it.
#[derive(Clone, Debug)]
pub struct Removed {
    /// The member anchor `claim/C[X, Y]`.
    pub anchor: String,
    /// The verdict on the declared flows of the head.
    pub verdict: grimble_model::claim::Verdict,
    /// Where the base member sits.
    pub site: (String, (usize, usize)),
}

/// Judge the members an unapproved edit removed against the base member set (claim-compaction.md S5): the model check has
/// no base, so it never sees them. `model` is the model after [`apply`], which put the members back.
// frob:ticket 01MB9N5JXSFWQY6R0W4C93J93F
#[must_use]
pub fn removed_verdicts(
    files: &grimble_model::ModelFiles,
    model: &Model,
    pending: &[Pending],
) -> Vec<Removed> {
    let mut members = Vec::new();
    for anchor in pending
        .iter()
        .filter(|p| is_claim(&p.subject))
        .flat_map(|p| &p.flows)
    {
        let (Some(e), Some(ends)) = (model.entities.get(anchor), member_ends(anchor)) else {
            continue;
        };
        if e.dep.is_none() && e.noflow.is_none() {
            continue;
        }
        members.push((
            grimble_model::RemovedMember {
                anchor: anchor.clone(),
                ends,
                depends: e.dep.is_some(),
            },
            (e.file.clone(), (e.span.start, e.span.end)),
        ));
    }
    let wanted: Vec<_> = members.iter().map(|(m, _)| m.clone()).collect();
    grimble_model::judge_removed(files, &wanted)
        .into_iter()
        .zip(members)
        .map(|((anchor, verdict), (_, site))| Removed {
            anchor,
            verdict,
            site,
        })
        .collect()
}

/// Raise the findings of [`removed_verdicts`]: CLAIM001 when refuted, CLAIM003 when undecided.
// frob:ticket 01MB9N5JXSFWQY6R0W4C93J93F
pub(crate) fn judge_removed(
    files: &grimble_model::ModelFiles,
    model: &Model,
    pending: &[Pending],
    out: &mut Output,
) {
    use grimble_model::claim::Verdict;
    let said = "this member was removed by an edit nobody approved, so the base member stays in force; a reviewer approves the removal with `grimble approve flows`";
    for r in removed_verdicts(files, model, pending) {
        let site = Some((r.site.0.as_str(), r.site.1));
        match r.verdict {
            Verdict::Satisfied => {}
            Verdict::Refuted(m) => out.fire(
                "CLAIM001",
                Severity::Error,
                format!("{m} ({said})"),
                &r.anchor,
                site,
            ),
            Verdict::Unresolved(m) => out.unresolved(
                "CLAIM003",
                Reason::UnresolvedEdge,
                &format!("{m} ({said})"),
                &r.anchor,
                site,
            ),
        }
    }
}
