//! Ledger operations: the mutations and queries behind the ticket verbs.

use std::collections::{BTreeMap, BTreeSet};

use gob_git::{CommitOptions, Oid, RelPath};
use schemars::JsonSchema;
use serde::Serialize;

use crate::error::{LedgerError, Result};
use crate::event::{
    AliasData, CommentData, CreateData, Event, EventBody, FieldChange, LinkData, TransitionData,
};
use crate::guards::{CloseContext, CloseGuard, LeaseCheck};
use crate::id::{EventId, TicketId};
use crate::index::{ListFilter, Summary};
use crate::layout::Layout;
use crate::ledger::{Applied, Ledger, Synced};
use crate::links::{Edge, check_add, check_parent};
use crate::model::{
    Category, Class, CommentSubtype, Link, LinkKind, LinkOp, Outcome, Points, Priority, Stamp,
    Ticket, TicketType,
};
use crate::reindex::{Move, ReindexOptions, Tree, reindex};
use crate::schema::{FieldKind, field, get_field, set_acceptance, set_field};

/// The dispatch order of `doable` and board NEXT: class lane (expedite, then fixed-date by due), then priority high to low, then oldest first.
///
/// There is no stored `rank` field yet; when one lands it slots in between priority and age (tickets.md section 3).
// frob:ticket 01M4A12XB7EDWJ1FX8BN9XHZS1
#[must_use]
pub fn doable_cmp(a: &Summary, b: &Summary) -> std::cmp::Ordering {
    let lane = |s: &Summary| match s.class {
        Class::Expedite => 0_u8,
        Class::FixedDate => 1,
        Class::Standard | Class::Intangible => 2,
    };
    let due = |s: &Summary| {
        if s.class == Class::FixedDate {
            s.due.map_or(i64::MAX, Stamp::unix)
        } else {
            0
        }
    };
    lane(a)
        .cmp(&lane(b))
        .then_with(|| due(a).cmp(&due(b)))
        .then_with(|| b.priority.cmp(&a.priority))
        .then_with(|| a.created.unix().cmp(&b.created.unix()))
        .then_with(|| a.id.cmp(&b.id))
}

/// A request to create a ticket.
#[derive(Debug, Clone)]
pub struct NewTicket {
    /// Title (required, non-empty).
    pub title: String,
    /// Ticket type.
    pub ty: TicketType,
    /// Starting category: `triage` or `todo`.
    pub category: Category,
    /// Priority.
    pub priority: Priority,
    /// Class of service.
    pub class: Class,
    /// Story points.
    pub points: Option<Points>,
    /// Parent ticket (must exist).
    pub parent: Option<TicketId>,
    /// Tickets that block this one (must exist).
    pub blocked_by: Vec<TicketId>,
    /// Scope globs.
    pub scope: Vec<String>,
    /// Labels.
    pub labels: Vec<String>,
    /// Acceptance criteria.
    pub acceptance: Vec<String>,
    /// Markdown body.
    pub body: String,
    /// Idempotency key: the same key returns the same ticket.
    pub idempotency_key: Option<String>,
    /// Story persona.
    pub persona: Option<String>,
    /// Story capability.
    pub capability: Option<String>,
    /// Story outcome text.
    pub outcome_text: Option<String>,
    /// Flavour.
    pub flavour: Option<String>,
    /// Assignee.
    pub assignee: Option<String>,
    /// Aliases (v1 ids).
    pub aliases: Vec<String>,
    /// Design anchors implemented (`design:<anchor>`).
    pub implements: Vec<String>,
}

impl NewTicket {
    /// A request with `title` and `ty`, medium priority, category `todo`, all else empty.
    pub fn new(title: impl Into<String>, ty: TicketType) -> Self {
        Self {
            title: title.into(),
            ty,
            category: Category::Todo,
            priority: Priority::Medium,
            class: Class::Standard,
            points: None,
            parent: None,
            blocked_by: Vec::new(),
            scope: Vec::new(),
            labels: Vec::new(),
            acceptance: Vec::new(),
            body: String::new(),
            idempotency_key: None,
            persona: None,
            capability: None,
            outcome_text: None,
            flavour: None,
            assignee: None,
            aliases: Vec::new(),
            implements: Vec::new(),
        }
    }
}

/// A patch for `update`: field sets, list edits and explicit clears.
#[derive(Debug, Clone, Default)]
pub struct Patch {
    /// `(field, new value)`; `None` unsets an optional field.
    pub sets: Vec<(String, Option<toml::Value>)>,
    /// Labels to add.
    pub add_labels: Vec<String>,
    /// Labels to remove.
    pub remove_labels: Vec<String>,
    /// Scope globs to add (no-op when present).
    pub add_scope: Vec<String>,
    /// Scope globs to remove (no-op when absent).
    pub remove_scope: Vec<String>,
    /// List fields to empty; the only way to empty a list.
    pub clears: Vec<String>,
    /// Acceptance criteria to append, each taken whole (never split on commas); present texts are no-ops.
    pub add_acceptance: Vec<String>,
    /// 1-based positions, as `show` numbers them in the current list, of criteria to remove.
    pub remove_acceptance: Vec<usize>,
    /// Empty the acceptance list (applied before the adds).
    pub clear_acceptance: bool,
    /// Reason recorded on the events (required when changing `flavour`).
    pub reason: Option<String>,
}

/// A link as shown on a ticket.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct LinkView {
    /// Kind, spelled from the shown ticket's side.
    pub kind: LinkKind,
    /// The other ticket.
    pub id: TicketId,
    /// Its handle, or `None` when it does not exist (dangling).
    pub handle: Option<String>,
    /// Its title.
    pub title: Option<String>,
    /// Its category.
    pub category: Option<Category>,
}

/// Everything `show` reports about a ticket.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct TicketView {
    /// The index row.
    pub summary: Summary,
    /// The full document.
    pub ticket: Ticket,
    /// Links stored on this ticket.
    pub outgoing: Vec<LinkView>,
    /// Links stored on other tickets that point here, spelled from this side.
    pub incoming: Vec<LinkView>,
    /// Tickets whose parent is this one.
    pub children: Vec<Summary>,
}

/// One ticket of [`Ledger::close_batch`].
pub struct BatchClose<'a> {
    /// The ticket to close.
    pub id: TicketId,
    /// Events committed ahead of the transition (the `land` event, audit comments).
    pub before: Vec<EventBody>,
    /// The outcome it closes with.
    pub outcome: Outcome,
    /// Why, when the outcome needs a reason.
    pub reason: Option<String>,
    /// Guards that must all pass before anything is written.
    pub guards: Vec<&'a dyn CloseGuard>,
}

impl Ledger {
    /// Resolve a full ULID, `~suffix` handle or alias to one ticket.
    ///
    /// # Errors
    ///
    /// [`LedgerError::NotFound`], [`LedgerError::Ambiguous`] or a store failure.
    pub fn resolve(&self, input: &str) -> Result<TicketId> {
        self.synced()?.index.resolve(input)
    }

    /// Summaries matching `filter`, from the index.
    ///
    /// # Errors
    ///
    /// Store failures.
    pub fn list(&self, filter: &ListFilter) -> Result<Vec<Summary>> {
        self.synced()?.index.list(filter)
    }

    /// The summary of each of `ids` from one view of the index; a ticket that does not exist is absent.
    ///
    /// Equal to [`Self::show`]`(id)?.summary` per id, without syncing the index once per ticket.
    ///
    /// # Errors
    ///
    /// Store failures.
    // frob:ticket 01M92Y4FMXMDA2EQM1G1DR1HHS
    pub fn summaries_of(&self, ids: &[TicketId]) -> Result<BTreeMap<TicketId, Summary>> {
        let s = self.synced()?;
        let mut out = BTreeMap::new();
        for id in ids {
            if let Some(found) = s.index.summary(*id)? {
                out.insert(*id, found);
            }
        }
        Ok(out)
    }

    /// The coverage map of every ticket against the live `claims`, from the cached view (no network).
    ///
    /// # Errors
    ///
    /// Store failures.
    // frob:ticket 01M5DJ4K69T67D50C19B4NY6RM
    pub fn cover_map(
        &self,
        claims: std::collections::HashMap<TicketId, crate::claim_cover::Claim>,
    ) -> Result<crate::claim_cover::CoverMap> {
        Self::cover_from(&self.synced()?, claims)
    }

    /// Build the coverage map from an already synced view; an empty claim set skips reading the tree.
    fn cover_from(
        s: &Synced,
        claims: std::collections::HashMap<TicketId, crate::claim_cover::Claim>,
    ) -> Result<crate::claim_cover::CoverMap> {
        use crate::claim_cover::{CoverMap, Node};
        if claims.is_empty() {
            return Ok(CoverMap::default());
        }
        let nodes = s
            .index
            .list(&ListFilter::default())?
            .into_iter()
            .map(|t| Node {
                id: t.id,
                parent: t.parent,
                epic: t.ty == TicketType::Epic,
                open: !t.category.is_terminal(),
            });
        Ok(CoverMap::new(nodes, claims))
    }

    /// Tickets in `todo` with no open blocker whose scope is lease-free.
    ///
    /// Epics are excluded: they cannot be worked directly (tickets.md section 3).
    ///
    /// # Errors
    ///
    /// Store failures.
    pub fn doable(&self, lease: &dyn LeaseCheck) -> Result<Vec<Summary>> {
        self.doable_in(lease, None, None)
    }

    /// [`Ledger::doable`] restricted to tickets whose scope touches `krate` and/or a crate of `product`.
    // frob:ticket 01M96DJK1MV847FY362DVNNMMG
    ///
    /// # Errors
    ///
    /// Store failures.
    pub fn doable_in(
        &self,
        lease: &dyn LeaseCheck,
        krate: Option<&str>,
        product: Option<&str>,
    ) -> Result<Vec<Summary>> {
        let s = self.synced()?;
        tracing::debug!(?krate, ?product, "doable: org filters");
        let candidates = s.index.list(&ListFilter {
            category: Some(Category::Todo),
            blocked: Some(false),
            krate: krate.map(str::to_owned),
            product: product.map(str::to_owned),
            ..ListFilter::default()
        })?;
        // frob:ticket 01M5DJ4K69T67D50C19B4NY6RM
        let cover = Self::cover_from(&s, lease.claims())?;
        let viewer = self.actor().unwrap_or_default();
        let mut open = Vec::new();
        for c in candidates {
            if c.ty == TicketType::Epic {
                continue;
            }
            if cover.blocked_for(c.id, &viewer) {
                tracing::debug!(ticket = %c.id, "excluded from doable: covered by another holder's claim");
                continue;
            }
            open.push(c);
        }
        let ids: Vec<TicketId> = open.iter().map(|c| c.id).collect();
        let mut scopes = s.index.scopes(&ids)?;
        let mut out = Vec::new();
        for c in open {
            let scope = scopes.remove(&c.id).unwrap_or_default();
            if lease.is_free(&c, &scope) {
                out.push(c);
            } else {
                tracing::debug!(ticket = %c.id, "excluded from doable by lease check");
            }
        }
        out.sort_by(doable_cmp);
        Ok(out)
    }

    /// The full view of ticket `id`.
    ///
    /// # Errors
    ///
    /// [`LedgerError::NotFound`] or store failures.
    // frob:ticket 01M963JVN870TV2M6QB85QJX1K
    pub fn show(&self, id: TicketId) -> Result<TicketView> {
        let s = self.synced()?;
        Self::view_in(&s, id)
    }

    /// The full view of every ticket in `ids` from one sync of the index, keyed by id.
    ///
    /// Equal to [`Self::show`] per id, without syncing the index once per ticket.
    ///
    /// # Errors
    ///
    /// [`LedgerError::NotFound`] when any ticket is absent, or store failures.
    // frob:ticket 01M963JVN870TV2M6QB85QJX1K
    pub fn show_many(&self, ids: &[TicketId]) -> Result<BTreeMap<TicketId, TicketView>> {
        if ids.is_empty() {
            return Ok(BTreeMap::new());
        }
        let s = self.synced()?;
        let mut out = BTreeMap::new();
        for id in ids {
            if !out.contains_key(id) {
                out.insert(*id, Self::view_in(&s, *id)?);
            }
        }
        Ok(out)
    }

    /// The view of ticket `id` against an already synced index.
    // frob:ticket 01M963JVN870TV2M6QB85QJX1K
    fn view_in(s: &Synced, id: TicketId) -> Result<TicketView> {
        let (summary, ticket) = Self::load(s, id)?;
        let describe = |kind: LinkKind, other: TicketId| -> Result<LinkView> {
            let found = s.index.summary(other)?;
            Ok(LinkView {
                kind,
                id: other,
                handle: found.as_ref().map(|x| x.handle.clone()),
                title: found.as_ref().map(|x| x.title.clone()),
                category: found.as_ref().map(|x| x.category),
            })
        };
        let outgoing = ticket
            .front
            .links
            .iter()
            .map(|l| describe(l.kind, l.target))
            .collect::<Result<Vec<_>>>()?;
        let incoming = s
            .index
            .incoming(id)?
            .into_iter()
            .map(|(k, src)| describe(k, src))
            .collect::<Result<Vec<_>>>()?;
        let children = s.index.list(&ListFilter {
            parent: Some(id),
            ..ListFilter::default()
        })?;
        Ok(TicketView {
            summary,
            ticket,
            outgoing,
            incoming,
            children,
        })
    }

    /// The events of ticket `id` at the ledger tip, in fold order.
    ///
    /// # Errors
    ///
    /// [`LedgerError::NotFound`] when the ticket is absent, or store failures.
    pub fn events(&self, id: TicketId) -> Result<Vec<Event>> {
        let s = self.synced()?;
        Self::load(&s, id)?;
        match s.tip {
            Some(tip) => self.read_events_at(&tip.to_string(), id),
            None => Ok(Vec::new()),
        }
    }

    /// The events of every ticket in `ids` at the ledger tip, from one sync and one tree walk (none for an empty `ids`).
    ///
    /// # Errors
    ///
    /// [`LedgerError::NotFound`] when any ticket is absent, or store failures.
    // frob:ticket 01M4BH8WMBDTAT4R0ST9VT321D
    // frob:ticket 01M963JVN870TV2M6QB85QJX1K
    pub fn events_many(&self, ids: &BTreeSet<TicketId>) -> Result<BTreeMap<TicketId, Vec<Event>>> {
        if ids.is_empty() {
            return Ok(BTreeMap::new());
        }
        let s = self.synced()?;
        for id in ids {
            Self::require_exists(&s, *id)?;
        }
        match s.tip {
            Some(tip) => self.read_events_many_at(&tip.to_string(), ids),
            None => Ok(ids.iter().map(|id| (*id, Vec::new())).collect()),
        }
    }

    /// The v1 aliases of every ticket in `ids`, from one sync (a ticket without aliases maps to an empty list).
    ///
    /// # Errors
    ///
    /// [`LedgerError::NotFound`] when any ticket is absent, or store failures.
    // frob:ticket 01M4GKAYSGHAE5QAXN1BJBTQN2
    pub fn aliases_many(
        &self,
        ids: &BTreeSet<TicketId>,
    ) -> Result<BTreeMap<TicketId, Vec<String>>> {
        let s = self.synced()?;
        let mut out = BTreeMap::new();
        for id in ids {
            let (_, ticket) = Self::load(&s, *id)?;
            out.insert(*id, ticket.front.aliases.clone());
        }
        Ok(out)
    }

    // frob:ticket 01M6BYKR12BCNQ3P3BR3J3AR58
    /// Every ticket that carries `implements` links, with the facts the design overlay needs.
    ///
    /// # Errors
    ///
    /// Store failures.
    pub fn design_links(&self) -> Result<Vec<(crate::design::TicketFacts, Vec<String>)>> {
        let s = self.synced()?;
        let mut out = Vec::new();
        for summary in s.index.list(&ListFilter::default())? {
            let (_, ticket) = Self::load(&s, summary.id)?;
            if ticket.front.implements.is_empty() {
                continue;
            }
            out.push((
                crate::design::TicketFacts {
                    id: summary.id,
                    category: summary.category,
                    outcome: summary.outcome,
                },
                ticket.front.implements.clone(),
            ));
        }
        tracing::debug!(tickets = out.len(), "design links read");
        Ok(out)
    }

    // frob:ticket 01M69J39HA547HNNCMCAMNDCCT
    /// The design clause anchors (`KIND/NAME/verified_by[i]`) that each ticket's passed attestations carry as facts.
    ///
    /// Only tickets that implement a design anchor are read. Within one attestation reference the latest record decides, so a later failing or unmeasured record withdraws an earlier pass. Tickets with no such fact are left out.
    ///
    /// # Errors
    ///
    /// Store failures.
    pub fn passed_attestation_facts(&self) -> Result<Vec<(TicketId, Vec<String>)>> {
        let mut out = Vec::new();
        for (facts, _) in self.design_links()? {
            let mut latest: std::collections::BTreeMap<String, Vec<String>> =
                std::collections::BTreeMap::new();
            for event in self.events(facts.id)? {
                let EventBody::Evidence(data) = &event.body else {
                    continue;
                };
                let text = |k: &str| data.record.get(k).and_then(toml::Value::as_str);
                if text("provider") != Some("attestation") {
                    continue;
                }
                let anchors = if crate::fold::evidence_passes(data) {
                    data.record
                        .get("attestation")
                        .and_then(|a| a.get("facts"))
                        .and_then(toml::Value::as_array)
                        .into_iter()
                        .flatten()
                        .filter_map(toml::Value::as_str)
                        .filter(|f| crate::design::row_anchor_parts(f).is_some())
                        .map(str::to_owned)
                        .collect()
                } else {
                    Vec::new()
                };
                latest.insert(text("ref").unwrap_or_default().to_owned(), anchors);
            }
            let rows: Vec<String> = latest.into_values().flatten().collect();
            if !rows.is_empty() {
                out.push((facts.id, rows));
            }
        }
        tracing::debug!(tickets = out.len(), "passed attestation anchors read");
        Ok(out)
    }

    // frob:ticket 01M69J39HA547HNNCMCAMNDCCT
    /// The verdict of every `manual` `verified_by` row of `graph` from this ledger (grmb-spec 12.8, D202).
    ///
    /// # Errors
    ///
    /// Store failures.
    pub fn manual_row_verdicts(
        &self,
        graph: &crate::design::DesignGraph,
    ) -> Result<Vec<(String, crate::design::RowVerdict)>> {
        Ok(crate::design::manual_row_verdicts(
            graph,
            &self.design_links()?,
            &self.passed_attestation_facts()?,
        ))
    }

    // frob:ticket 01M44C546DQRE4D11HHPM0HX6M
    pub(crate) fn load(s: &Synced, id: TicketId) -> Result<(Summary, Ticket)> {
        let not_found = || LedgerError::NotFound {
            input: id.to_string(),
        };
        let summary = s.index.summary(id)?.ok_or_else(not_found)?;
        let ticket = s.index.get(id)?.ok_or_else(not_found)?;
        Ok((summary, ticket))
    }

    pub(crate) fn already(s: &Synced, id: TicketId) -> Result<Applied> {
        let (summary, ticket) = Self::load(s, id)?;
        Ok(Applied {
            ticket,
            handle: summary.handle,
            events: Vec::new(),
            already: true,
            commit: None,
            warnings: Vec::new(),
        })
    }

    fn require_exists(s: &Synced, id: TicketId) -> Result<()> {
        if s.index.summary(id)?.is_some() {
            Ok(())
        } else {
            Err(LedgerError::NotFound {
                input: id.to_string(),
            })
        }
    }

    /// Create a ticket; a repeated idempotency key returns the first ticket with `already`.
    ///
    /// # Errors
    ///
    /// [`LedgerError::Invalid`] for an empty title or a category other than
    /// triage or todo, [`LedgerError::NotFound`] for a missing parent or
    /// blocker, plus git and store failures.
    pub fn new_ticket(&self, req: NewTicket) -> Result<Applied> {
        let s = self.synced()?;
        if let Some(key) = &req.idempotency_key
            && let Some(id) = s.index.find_by_key(key)?
        {
            tracing::info!(ticket = %id, key, "idempotent new returned the existing ticket");
            return Self::already(&s, id);
        }
        if req.title.trim().is_empty() {
            return Err(LedgerError::invalid("a ticket needs a non-empty title"));
        }
        if !matches!(req.category, Category::Triage | Category::Todo) {
            return Err(LedgerError::invalid(
                "a new ticket starts in triage or todo",
            ));
        }
        self.check_points("points", req.points)?;
        if let Some(p) = req.parent {
            Self::require_exists(&s, p)?;
        }
        for b in &req.blocked_by {
            Self::require_exists(&s, *b)?;
        }
        let mut links: Vec<Link> = req
            .blocked_by
            .iter()
            .map(|t| Link {
                kind: LinkKind::BlockedBy,
                target: *t,
            })
            .collect();
        links.sort();
        links.dedup();
        let actor = self.actor()?;
        let id = TicketId::mint();
        let event = Event::new(
            self.now(),
            &actor,
            EventBody::Create(Box::new(CreateData {
                title: req.title.trim().to_owned(),
                ty: req.ty,
                category: req.category,
                priority: req.priority,
                class: req.class,
                due: None,
                flavour: req.flavour,
                points: req.points,
                parent: req.parent,
                assignee: req.assignee,
                persona: req.persona,
                capability: req.capability,
                outcome_text: req.outcome_text,
                idempotency_key: req.idempotency_key,
                aliases: req.aliases,
                implements: req.implements,
                labels: dedup(req.labels),
                scope: req.scope,
                acceptance: req.acceptance,
                body: req.body,
                links,
            })),
        );
        drop(s);
        self.commit_events("new", id, &[event])
    }

    /// Apply a patch to ticket `id`; an empty effective patch is `already`.
    ///
    /// # Errors
    ///
    /// [`LedgerError::Invalid`] for unknown, unsettable or mistyped fields, a
    /// `flavour` change without a reason, or an empty title;
    /// [`LedgerError::LinkRejected`] for a parent cycle; plus lookup and store failures.
    pub fn update(&self, id: TicketId, patch: &Patch) -> Result<Applied> {
        // frob:ticket 01M8M95BQYQ4BRCEBY9BMTYJ7P
        // The patch is planned against one tip and committed only on that tip; a writer that got in
        // between sends us back to re-plan, so `--add-label` from many callers keeps every label.
        // Queueing at the gate first keeps that re-planning rare when many callers race.
        let _gate = crate::write_gate::WriteGate::enter(self.index_path());
        for attempt in 0..crate::ledger::TIP_RETRIES {
            let s = self.synced()?;
            let tip = s.tip;
            let (_, events) = self.plan_update(&s, id, patch)?;
            if !s.still_at_tip()? {
                tracing::debug!(ticket = %id, attempt, "index moved while planning; re-planning the update");
                std::thread::sleep(crate::ledger::tip_backoff(attempt));
                continue;
            }
            if events.is_empty() {
                return Self::already(&s, id);
            }
            drop(s);
            match self.commit_events_at("update", id, &events, Some(tip)) {
                Err(LedgerError::Git(gob_git::GitError::TipMoved { .. })) => {
                    tracing::debug!(ticket = %id, attempt, "ledger tip moved; re-planning the update");
                    std::thread::sleep(crate::ledger::tip_backoff(attempt));
                }
                other => return other,
            }
        }
        Err(crate::ledger::tip_exhausted(
            self.ledger_ref().unwrap_or_default(),
        ))
    }

    /// Apply `patch` and add a comment to ticket `id` as ONE ledger commit.
    ///
    /// # Errors
    ///
    /// Everything [`Ledger::update`] and [`Ledger::comment`] refuse, before anything is written.
    pub fn update_with_comment(
        &self,
        id: TicketId,
        patch: &Patch,
        subtype: CommentSubtype,
        body: &str,
    ) -> Result<Applied> {
        if body.trim().is_empty() {
            return Err(LedgerError::invalid("a comment needs a non-empty body"));
        }
        // frob:ticket 01M8M95BQYQ4BRCEBY9BMTYJ7P
        let _gate = crate::write_gate::WriteGate::enter(self.index_path());
        for attempt in 0..crate::ledger::TIP_RETRIES {
            let s = self.synced()?;
            let tip = s.tip;
            let (_, mut events) = self.plan_update(&s, id, patch)?;
            if !s.still_at_tip()? {
                tracing::debug!(ticket = %id, attempt, "index moved while planning; re-planning the update");
                std::thread::sleep(crate::ledger::tip_backoff(attempt));
                continue;
            }
            events.push(Event::new(
                self.now(),
                &self.actor()?,
                EventBody::Comment(CommentData {
                    subtype,
                    body: body.to_owned(),
                }),
            ));
            drop(s);
            tracing::debug!(ticket = %id, events = events.len(), "coalesced update and comment");
            match self.commit_events_at("update", id, &events, Some(tip)) {
                Err(LedgerError::Git(gob_git::GitError::TipMoved { .. })) => {
                    tracing::debug!(ticket = %id, attempt, "ledger tip moved; re-planning the update");
                    std::thread::sleep(crate::ledger::tip_backoff(attempt));
                }
                other => return other,
            }
        }
        Err(crate::ledger::tip_exhausted(
            self.ledger_ref().unwrap_or_default(),
        ))
    }

    /// The scope globs ticket `id` would have after `patch`, without writing anything.
    ///
    /// Runs the same validation as [`Ledger::update`], so a patch that update
    /// would refuse is refused here with the same error.
    ///
    /// # Errors
    ///
    /// The errors of [`Ledger::update`].
    pub fn scope_after(&self, id: TicketId, patch: &Patch) -> Result<Vec<String>> {
        let s = self.synced()?;
        let (work, _) = self.plan_update(&s, id, patch)?;
        Ok(work.front.scope)
    }

    /// The 1-based acceptance positions (in the current list) that `patch` would remove, nothing written.
    ///
    /// Covers `--remove-acceptance` and `--clear-acceptance`; runs the same
    /// validation as [`Ledger::update`].
    ///
    /// # Errors
    ///
    /// The errors of [`Ledger::update`].
    pub fn acceptance_removed(&self, id: TicketId, patch: &Patch) -> Result<Vec<usize>> {
        let s = self.synced()?;
        let (_, events) = self.plan_update(&s, id, patch)?;
        let mut gone = Vec::new();
        for ev in &events {
            if let EventBody::Field(c) = &ev.body
                && c.field == "acceptance"
                && let Some(map) = &c.moved
            {
                gone.extend(
                    map.iter()
                        .enumerate()
                        .filter(|(_, m)| **m == 0)
                        .map(|(i, _)| i + 1),
                );
            }
        }
        Ok(gone)
    }

    /// Where positions recorded at event `since` (an evidence event's `accepts`) sit now; `None` when removed.
    ///
    /// # Errors
    ///
    /// Store failures reading the events.
    pub fn criteria_now(
        &self,
        id: TicketId,
        since: EventId,
        accepts: &[usize],
    ) -> Result<Vec<Option<usize>>> {
        let Some(tip) = self.tip()? else {
            return Ok(accepts.iter().map(|n| Some(*n)).collect());
        };
        let events = self.read_events_at(&tip.to_string(), id)?;
        Ok(crate::fold::remap_accepts(&events, since, accepts))
    }

    /// Refuse points the configured `[pm] point_scale` does not allow.
    // frob:ticket 01M4FDAKV07ZFX861ZHJKMRAQ6
    fn check_points(&self, field: &str, points: Option<crate::model::Points>) -> Result<()> {
        if let (Some(n), "points") = (points, field) {
            self.point_scale()
                .check(n)
                .map_err(|e| LedgerError::invalid(e.to_string()))?;
        }
        Ok(())
    }

    // frob:ticket 01M963JV10EAW645ZDPKPZ121T
    /// Validate `patch` against ticket `id`: the ticket after it and the events it would write.
    fn plan_update(&self, s: &Synced, id: TicketId, patch: &Patch) -> Result<(Ticket, Vec<Event>)> {
        self.plan_update_over(s, id, patch, &BTreeMap::new())
    }

    // frob:ticket 01MAGAY07GNYZ9FG1236FA72CA
    /// Refuse parent `p` for ticket `id` when it is unknown or would close a cycle, counting parents in `moved`.
    fn check_new_parent(
        s: &Synced,
        id: TicketId,
        p: &str,
        moved: &BTreeMap<TicketId, Option<TicketId>>,
    ) -> Result<()> {
        let parent: TicketId = p
            .parse()
            .map_err(|e: crate::id::ParseIdError| LedgerError::invalid(e.to_string()))?;
        Self::require_exists(s, parent)?;
        let parent_of = |t: TicketId| match moved.get(&t) {
            Some(p) => Ok(*p),
            None => Ok(s.index.summary(t)?.and_then(|x| x.parent)),
        };
        check_parent(&parent_of, id, parent)?;
        Ok(())
    }

    // frob:ticket 01MAGAY07GNYZ9FG1236FA72CA
    /// [`Self::plan_update`] where `moved` holds parents earlier items of one batch already set, so a cycle through them is seen.
    pub(crate) fn plan_update_over(
        &self,
        s: &Synced,
        id: TicketId,
        patch: &Patch,
        moved: &BTreeMap<TicketId, Option<TicketId>>,
    ) -> Result<(Ticket, Vec<Event>)> {
        let (_, current) = Self::load(s, id)?;
        let actor = self.actor()?;
        let mut work = current;
        let mut events = Vec::new();
        for (name, new) in &patch.sets {
            let old = get_field(&work, name);
            if is_list_field(name) && new.as_ref().is_none_or(is_empty_list) {
                return Err(LedgerError::invalid(format!(
                    "refusing to empty list field `{name}` with --set; use --clear {name} to empty it"
                )));
            }
            if old == *new {
                continue;
            }
            if name == "title"
                && new
                    .as_ref()
                    .and_then(toml::Value::as_str)
                    .is_none_or(|t| t.trim().is_empty())
            {
                return Err(LedgerError::invalid("a ticket needs a non-empty title"));
            }
            if name == "flavour" && patch.reason.as_deref().is_none_or(str::is_empty) {
                return Err(LedgerError::invalid("changing flavour needs --reason"));
            }
            if name == "parent"
                && let Some(p) = new.as_ref().and_then(toml::Value::as_str)
            {
                Self::check_new_parent(s, id, p, moved)?;
            }
            set_field(&mut work, name, new.as_ref()).map_err(LedgerError::invalid)?;
            self.check_points(name, work.front.points)?;
            events.push(Event::new(
                self.now(),
                &actor,
                EventBody::Field(FieldChange {
                    field: name.clone(),
                    old,
                    new: new.clone(),
                    reason: patch.reason.clone(),
                    moved: None,
                }),
            ));
        }
        for name in &patch.clears {
            if !is_list_field(name) {
                let hint = if name == "acceptance" {
                    "; use --clear-acceptance for acceptance criteria"
                } else {
                    ""
                };
                return Err(LedgerError::invalid(format!(
                    "--clear applies to list fields only, and `{name}` is not one{hint}"
                )));
            }
            let old = get_field(&work, name);
            if old.is_none() {
                continue;
            }
            set_field(&mut work, name, None).map_err(LedgerError::invalid)?;
            tracing::info!(ticket = %id, field = %name, "list field cleared");
            events.push(Event::new(
                self.now(),
                &actor,
                EventBody::Field(FieldChange {
                    field: name.clone(),
                    old,
                    new: None,
                    reason: patch.reason.clone(),
                    moved: None,
                }),
            ));
        }
        if let Some(change) = edit_acceptance(&mut work, patch)? {
            tracing::info!(ticket = %id, "acceptance criteria edited");
            events.push(Event::new(self.now(), &actor, EventBody::Field(change)));
        }
        let edits = [
            ("labels", &patch.add_labels, &patch.remove_labels),
            ("scope", &patch.add_scope, &patch.remove_scope),
        ];
        for (name, add, remove) in edits {
            if let Some(change) = edit_list(&mut work, name, add, remove)? {
                events.push(Event::new(
                    self.now(),
                    &actor,
                    EventBody::Field(FieldChange {
                        reason: patch.reason.clone(),
                        ..change
                    }),
                ));
            }
        }
        Ok((work, events))
    }

    // frob:ticket 01M963JV10EAW645ZDPKPZ121T
    /// Add the link `id --kind--> target`; an existing edge (either spelling) is `already`.
    ///
    /// # Errors
    ///
    /// [`LedgerError::LinkRejected`] for a self link, cycle, second origin,
    /// duplicate-of-duplicate or a non-story `enabler-for` target;
    /// [`LedgerError::NotFound`] for a missing ticket; plus store failures.
    pub fn link(&self, id: TicketId, kind: LinkKind, target: TicketId) -> Result<Applied> {
        let s = self.synced()?;
        Self::load(&s, id)?;
        Self::require_exists(&s, target)?;
        let edges = s.index.edges()?;
        if edges.contains(&Edge::normalize(id, kind, target)) {
            return Self::already(&s, id);
        }
        let ty_of = |t: TicketId| Ok(s.index.summary(t)?.map(|x| x.ty));
        check_add(&edges, &ty_of, id, kind, target)?;
        let actor = self.actor()?;
        let event = Event::new(
            self.now(),
            &actor,
            EventBody::Link(LinkData {
                op: LinkOp::Add,
                link: kind,
                target,
            }),
        );
        drop(s);
        self.commit_events("link", id, &[event])
    }

    /// Remove the link `id --kind--> target`, wherever either spelling is stored.
    ///
    /// # Errors
    ///
    /// [`LedgerError::NotFound`] for a missing ticket, plus store failures.
    pub fn unlink(&self, id: TicketId, kind: LinkKind, target: TicketId) -> Result<Applied> {
        let s = self.synced()?;
        let (_, here) = Self::load(&s, id)?;
        let there = s.index.get(target)?;
        let direct = Link { kind, target };
        let (owner, kind_stored, other) = if here.front.links.contains(&direct) {
            (id, kind, target)
        } else if let Some(t) = there
            && t.front.links.contains(&Link {
                kind: kind.inverse(),
                target: id,
            })
        {
            (target, kind.inverse(), id)
        } else {
            return Self::already(&s, id);
        };
        let actor = self.actor()?;
        let event = Event::new(
            self.now(),
            &actor,
            EventBody::Link(LinkData {
                op: LinkOp::Remove,
                link: kind_stored,
                target: other,
            }),
        );
        drop(s);
        self.commit_events("unlink", owner, &[event])
    }

    /// Add a comment event to ticket `id`.
    ///
    /// # Errors
    ///
    /// [`LedgerError::Invalid`] for an empty body, [`LedgerError::NotFound`], or store failures.
    pub fn comment(&self, id: TicketId, subtype: CommentSubtype, body: &str) -> Result<Applied> {
        if body.trim().is_empty() {
            return Err(LedgerError::invalid("a comment needs a non-empty body"));
        }
        let s = self.synced()?;
        Self::load(&s, id)?;
        let event = Event::new(
            self.now(),
            &self.actor()?,
            EventBody::Comment(CommentData {
                subtype,
                body: body.to_owned(),
            }),
        );
        drop(s);
        self.commit_events("comment", id, &[event])
    }

    /// Record `alias` (a tracker key such as `PROJ-123`) as an alias of ticket `id`; a present alias is `already`.
    ///
    /// # Errors
    ///
    /// [`LedgerError::Invalid`] for an empty alias or one with whitespace,
    /// [`LedgerError::NotFound`] for a missing ticket, plus store failures.
    pub fn add_alias(&self, id: TicketId, alias: &str) -> Result<Applied> {
        if alias.is_empty() || alias.chars().any(char::is_whitespace) {
            return Err(LedgerError::invalid(format!(
                "alias `{alias}` must be non-empty and free of whitespace"
            )));
        }
        let s = self.synced()?;
        let (_, ticket) = Self::load(&s, id)?;
        if ticket.front.aliases.iter().any(|a| a == alias) {
            tracing::debug!(ticket = %id, alias, "alias already present");
            return Self::already(&s, id);
        }
        drop(s);
        tracing::info!(ticket = %id, alias, "adding ticket alias");
        self.append(
            id,
            EventBody::AddAlias(AliasData {
                alias: alias.to_owned(),
            }),
        )
    }

    /// Append one event of an already-validated `body` to ticket `id` and commit it on the ledger ref.
    ///
    /// The event file is written, the ticket file re-folded from every event
    /// (so `ticket.md` keeps equalling the fold) and both committed with the
    /// ledger's CAS retry, exactly like the verbs. The commit verb is the
    /// event's kind. Callers own the validation of `Field` and `Transition`
    /// bodies; the producers of `Evidence`, `EvidenceBypass` and `Land` need none.
    ///
    /// # Errors
    ///
    /// [`LedgerError::Invalid`] for a `create` or uninterpreted body,
    /// [`LedgerError::NotFound`], or store failures.
    pub fn append(&self, id: TicketId, body: EventBody) -> Result<Applied> {
        self.append_many(id, vec![body])
    }

    /// Append several already-validated event `bodies` to ticket `id` in ONE ledger commit.
    ///
    /// Each body is checked exactly as [`Ledger::append`] checks one; the
    /// events are written together, the ticket file re-folded once and a single
    /// commit made, so a reader never sees a prefix of the batch. The commit
    /// verb is the first event's kind.
    ///
    /// # Errors
    ///
    /// [`LedgerError::Invalid`] for an empty batch or any `create` or
    /// uninterpreted body, [`LedgerError::NotFound`], or store failures.
    pub fn append_many(&self, id: TicketId, bodies: Vec<EventBody>) -> Result<Applied> {
        if bodies.is_empty() {
            return Err(LedgerError::invalid(
                "append_many needs at least one event body",
            ));
        }
        if bodies
            .iter()
            .any(|b| matches!(b, EventBody::Create(_) | EventBody::Other))
        {
            return Err(LedgerError::invalid(
                "append takes an interpreted, non-create event body",
            ));
        }
        let s = self.synced()?;
        Self::require_exists(&s, id)?;
        let actor = self.actor()?;
        let events: Vec<Event> = bodies
            .into_iter()
            .map(|body| Event::new(self.now(), &actor, body))
            .collect();
        drop(s);
        let verb = events[0].kind.clone();
        tracing::debug!(ticket = %id, events = events.len(), kind = %verb, "appending events");
        self.commit_events(&verb, id, &events)
    }

    /// Move `id` to `to` (a general transition for lease and workflow crates).
    ///
    /// Moving to `done` needs an outcome and bypasses close guards; use
    /// [`Ledger::close`] for the guarded path. A ticket already in `to` is `already`.
    ///
    /// # Errors
    ///
    /// [`LedgerError::Invalid`] when the outcome does not match `to`, plus lookup and store failures.
    pub fn transition(
        &self,
        id: TicketId,
        to: Category,
        outcome: Option<Outcome>,
        reason: Option<String>,
    ) -> Result<Applied> {
        self.transition_as("transition", id, to, outcome, reason)
    }

    /// [`Ledger::transition`] with the verb name used in the commit message.
    fn transition_as(
        &self,
        verb: &str,
        id: TicketId,
        to: Category,
        outcome: Option<Outcome>,
        reason: Option<String>,
    ) -> Result<Applied> {
        if (to == Category::Done) != outcome.is_some() {
            return Err(LedgerError::invalid(
                "an outcome goes with a move to done and with nothing else",
            ));
        }
        let s = self.synced()?;
        let (_, current) = Self::load(&s, id)?;
        if current.front.category == to && current.front.outcome == outcome {
            return Self::already(&s, id);
        }
        let event = Event::new(
            self.now(),
            &self.actor()?,
            EventBody::Transition(TransitionData {
                from: current.front.category,
                to,
                outcome,
                reason,
            }),
        );
        drop(s);
        self.commit_events(verb, id, &[event])
    }

    /// Close `id` with `outcome` after every guard passes; a repeat is `already`.
    ///
    /// # Errors
    ///
    /// [`LedgerError::GuardRefused`] when a guard refuses,
    /// [`LedgerError::Terminal`] when the ticket is done with another outcome,
    /// plus lookup and store failures.
    pub fn close(
        &self,
        id: TicketId,
        outcome: Option<Outcome>,
        reason: Option<String>,
        guards: &[&dyn CloseGuard],
    ) -> Result<Applied> {
        self.close_as("close", id, outcome, reason, guards)
    }

    fn close_as(
        &self,
        verb: &str,
        id: TicketId,
        outcome: Option<Outcome>,
        reason: Option<String>,
        guards: &[&dyn CloseGuard],
    ) -> Result<Applied> {
        let s = self.synced()?;
        let (summary, current) = Self::load(&s, id)?;
        if current.front.category == Category::Done {
            return match (outcome, current.front.outcome) {
                (None, _) => Self::already(&s, id),
                (Some(a), Some(b)) if a == b => Self::already(&s, id),
                (Some(a), b) => Err(LedgerError::Terminal {
                    message: format!(
                        "{} is already done with outcome {}; it cannot become {a}",
                        summary.handle,
                        b.map_or("none", Outcome::as_str)
                    ),
                }),
            };
        }
        let cx = CloseContext {
            ticket: &current,
            handle: &summary.handle,
            outcome,
        };
        for g in guards {
            if let Err(f) = g.check(&cx) {
                tracing::info!(ticket = %id, guard = g.name(), code = %f.code, "close guard refused");
                return Err(LedgerError::GuardRefused {
                    code: f.code,
                    message: f.message,
                    remedy: f.remedy,
                });
            }
        }
        let outcome = outcome.ok_or_else(|| LedgerError::GuardRefused {
            code: "E-CLOSE-OUTCOME".to_owned(),
            message: format!("closing {} needs an outcome", summary.handle),
            remedy: Some(format!(
                "frob ticket close {} --outcome done",
                summary.handle
            )),
        })?;
        drop(s);
        self.transition_as(verb, id, Category::Done, Some(outcome), reason)
    }

    // frob:ticket 01M4Z1N93S11HX3DGGKBJF5WGP
    /// Close several tickets, each after its guards pass, in ONE ledger commit.
    ///
    /// A ticket already done with the same outcome is `already` and writes
    /// nothing; any guard refusal or terminal conflict fails the whole batch
    /// before anything is written. Each item's `before` events (a `land`
    /// event, audit comments) are committed ahead of its transition to done.
    ///
    /// # Errors
    ///
    /// [`LedgerError::GuardRefused`], [`LedgerError::Terminal`], lookup and store failures.
    pub fn close_batch(&self, items: &[BatchClose<'_>]) -> Result<Vec<Applied>> {
        let s = self.synced()?;
        let mut writes: Vec<(TicketId, Vec<Event>)> = Vec::new();
        let mut already: Vec<(usize, Applied)> = Vec::new();
        for (i, item) in items.iter().enumerate() {
            let (summary, current) = Self::load(&s, item.id)?;
            if current.front.category == Category::Done {
                if current.front.outcome == Some(item.outcome) {
                    already.push((i, Self::already(&s, item.id)?));
                    continue;
                }
                return Err(LedgerError::Terminal {
                    message: format!(
                        "{} is already done with outcome {}; it cannot become {}",
                        summary.handle,
                        current.front.outcome.map_or("none", Outcome::as_str),
                        item.outcome
                    ),
                });
            }
            let cx = CloseContext {
                ticket: &current,
                handle: &summary.handle,
                outcome: Some(item.outcome),
            };
            for g in &item.guards {
                if let Err(f) = g.check(&cx) {
                    tracing::info!(ticket = %item.id, guard = g.name(), code = %f.code, "close guard refused in batch");
                    return Err(LedgerError::GuardRefused {
                        code: f.code,
                        message: f.message,
                        remedy: f.remedy,
                    });
                }
            }
            let actor = self.actor()?;
            let mut events: Vec<Event> = item
                .before
                .iter()
                .map(|b| Event::new(self.now(), &actor, b.clone()))
                .collect();
            events.push(Event::new(
                self.now(),
                &actor,
                EventBody::Transition(TransitionData {
                    from: current.front.category,
                    to: Category::Done,
                    outcome: Some(item.outcome),
                    reason: item.reason.clone(),
                }),
            ));
            writes.push((item.id, events));
        }
        drop(s);
        let mut applied = if writes.is_empty() {
            Vec::new()
        } else {
            self.commit_events_many("close", &writes)?
        };
        let mut out = Vec::with_capacity(items.len());
        for i in 0..items.len() {
            match already.iter().position(|(j, _)| *j == i) {
                Some(p) => out.push(already.remove(p).1),
                None => out.push(applied.remove(0)),
            }
        }
        Ok(out)
    }

    /// Drop `id`: close with outcome `wont-fix` and a required reason.
    ///
    /// # Errors
    ///
    /// [`LedgerError::Invalid`] without a reason, [`LedgerError::Terminal`] when
    /// already done with another outcome, plus lookup and store failures.
    pub fn drop_ticket(&self, id: TicketId, reason: &str) -> Result<Applied> {
        if reason.trim().is_empty() {
            return Err(LedgerError::invalid("drop needs a non-empty --reason"));
        }
        self.close_as(
            "drop",
            id,
            Some(Outcome::WontFix),
            Some(reason.to_owned()),
            &[],
        )
    }

    /// Reopen a done ticket into `todo`; a ticket that is not done is `already`.
    ///
    /// # Errors
    ///
    /// [`LedgerError::Invalid`] without a reason, plus lookup and store failures.
    pub fn reopen(&self, id: TicketId, reason: &str) -> Result<Applied> {
        if reason.trim().is_empty() {
            return Err(LedgerError::invalid("reopen needs a non-empty --reason"));
        }
        let s = self.synced()?;
        let (_, current) = Self::load(&s, id)?;
        if current.front.category != Category::Done {
            return Self::already(&s, id);
        }
        drop(s);
        self.transition_as("reopen", id, Category::Todo, None, Some(reason.to_owned()))
    }

    /// Markdown brief of ticket `id`: title, body, acceptance, scope, links and recent events.
    ///
    /// # Errors
    ///
    /// [`LedgerError::NotFound`] or store failures.
    pub fn brief(&self, id: TicketId) -> Result<String> {
        let view = self.show(id)?;
        let events = self.events(id)?;
        Ok(crate::brief::render(&view, &events))
    }

    /// [`Self::brief`] plus a Suggested commands section limited to the `suggested` commands whose program is in `allowed_tools`.
    ///
    /// # Errors
    ///
    /// [`LedgerError::NotFound`] or store failures.
    pub fn brief_with(
        &self,
        id: TicketId,
        suggested: &[String],
        allowed_tools: &[String],
    ) -> Result<String> {
        let view = self.show(id)?;
        let events = self.events(id)?;
        Ok(crate::brief::render_with(
            &view,
            &events,
            suggested,
            allowed_tools,
        ))
    }

    /// All ticket ids at the ledger tip (not the index): the ground truth for doctor and rules.
    ///
    /// # Errors
    ///
    /// Store failures.
    pub fn ticket_ids(&self) -> Result<BTreeSet<TicketId>> {
        let ref_name = self.ledger_ref()?;
        let Some(tip) = self.tip_of(&ref_name)? else {
            return Ok(BTreeSet::new());
        };
        Ok(self.ticket_ids_at(&tip.to_string())?.into_iter().collect())
    }

    /// The commit the ledger ref currently points at.
    ///
    /// # Errors
    ///
    /// Store failures.
    pub fn tip(&self) -> Result<Option<Oid>> {
        let ref_name = self.ledger_ref()?;
        self.tip_of(&ref_name)
    }

    /// Run the reindex function on the tip of the ticket branch and say what it would change.
    ///
    /// # Errors
    ///
    /// [`LedgerError::Invalid`] outside the ticket-branch layout, plus read and parse failures.
    // frob:ticket 01MAGHJP0293X049D36TJ8ACCK
    pub fn reindex_plan(&self) -> Result<ReindexPlan> {
        // frob:ticket 01M3ZX85X37W6QSQSJD1WYVKZG
        if self.layout() != Layout::Branch {
            return Err(LedgerError::invalid(
                "`ticket reindex` needs the ticket-branch layout (`[tickets] ref_mode = \"orphan\"`)",
            ));
        }
        let ref_name = self.ledger_ref()?;
        let Some(tip) = self.tip_of(&ref_name)? else {
            return Ok(ReindexPlan::default());
        };
        // The plan is a pure function of the tip tree, the version and the settings: a tip that was
        // already found current under the same inputs skips listing and reading ~47k blobs.
        let memo = self.reindex_memo(&tip);
        if memo.is_current() {
            return Ok(ReindexPlan::default());
        }
        let blobs = self.list_blobs(&format!("{tip}^{{tree}}"))?;
        let oids: Vec<Oid> = blobs.iter().map(|(_, oid)| *oid).collect();
        let before: Tree = blobs
            .into_iter()
            .map(|(path, _)| path)
            .zip(
                self.repo()
                    .read_blobs_capped(&oids, crate::ledger::MAX_BLOB_BYTES)?,
            )
            .collect();
        let opts = ReindexOptions {
            version: env!("CARGO_PKG_VERSION"),
            handle_min_len: self.config().handle_min_len,
            // frob:ticket 01M3ZX868H7TQ34ZDPXY13NRRG
            generators: crate::r#gen::GENERATORS,
            tour: &self.config().tour,
        };
        let out = reindex(&before, &opts)?;
        let mut changes: Vec<(String, Option<Vec<u8>>)> = Vec::new();
        for path in before.keys().filter(|p| !out.tree.contains_key(*p)) {
            changes.push((path.clone(), None));
        }
        for (path, bytes) in &out.tree {
            if before.get(path) != Some(bytes) {
                changes.push((path.clone(), Some(bytes.clone())));
            }
        }
        changes.sort_by(|a, b| a.0.cmp(&b.0));
        if changes.is_empty() {
            memo.record_current();
        }
        Ok(ReindexPlan {
            moves: out.moves,
            changes,
            as_of: out.as_of,
        })
    }

    /// The local memo of "this tip is already reindexed", keyed on everything the plan depends on.
    // frob:ticket 01MAGHJP0293X049D36TJ8ACCK
    fn reindex_memo(&self, tip: &Oid) -> ReindexMemo {
        let mut h = blake3::Hasher::new();
        h.update(tip.to_string().as_bytes());
        h.update(env!("CARGO_PKG_VERSION").as_bytes());
        h.update(&self.config().handle_min_len.to_le_bytes());
        h.update(format!("{:?}", self.config().tour).as_bytes());
        h.update(&crate::r#gen::GENERATORS.len().to_le_bytes());
        ReindexMemo {
            path: self
                .repo()
                .common_dir()
                .join("frob")
                .join("reindex-current"),
            key: h.finalize().to_hex().to_string(),
        }
    }

    /// Write the reindex commit (`tickets(reindex): after <event>`, trailer `Frob-Reindex`), or return `None` when the tree is current.
    ///
    /// `after` names the event that made the move necessary; the newest event of the tree when `None`.
    ///
    /// # Errors
    ///
    /// The errors of [`Ledger::reindex_plan`], plus git failures including exhausted retries.
    pub fn reindex_commit(&self, after: Option<EventId>) -> Result<Option<Oid>> {
        let plan = self.reindex_plan()?;
        if plan.changes.is_empty() {
            return Ok(None);
        }
        let after = after
            .map(|e| e.to_string())
            .or(plan.as_of)
            .unwrap_or_default();
        let message = format!(
            "tickets(reindex): after {after}\n\nFrob-Reindex: {}\n",
            env!("CARGO_PKG_VERSION")
        );
        let mut rel = Vec::with_capacity(plan.changes.len());
        for (path, bytes) in &plan.changes {
            rel.push((RelPath::new(path.clone())?, bytes.clone()));
        }
        let ref_name = self.ledger_write_ref()?;
        let opts = CommitOptions {
            cas_retries: self.config().cas_retries,
            author: None,
        };
        let out = self.repo().commit_paths(&ref_name, &rel, &message, &opts)?;
        tracing::info!(commit = %out.oid, moves = plan.moves.len(), files = rel.len(), "reindex commit");
        Ok(Some(out.oid))
    }

    /// Event ids written by a mutation, as strings (convenience for envelopes).
    pub fn event_strings(events: &[EventId]) -> Vec<String> {
        events.iter().map(ToString::to_string).collect()
    }
}

/// The on-disk record that one tip under one set of inputs needs no reindex.
struct ReindexMemo {
    path: std::path::PathBuf,
    key: String,
}

impl ReindexMemo {
    fn is_current(&self) -> bool {
        std::fs::read_to_string(&self.path).is_ok_and(|t| t.trim() == self.key)
    }

    /// Best effort: a read-only git dir only loses the speed-up.
    // frob:ticket 01MB83A9MGEVBB3PX8F7X5PFKF
    fn record_current(&self) {
        self.ensure_dir();
        self.write_key();
    }

    // frob:ticket 01MB83A9MGEVBB3PX8F7X5PFKF
    fn ensure_dir(&self) {
        let Some(dir) = self.path.parent() else {
            return;
        };
        if let Err(e) = std::fs::create_dir_all(dir) {
            tracing::debug!(error = %e, "reindex memo directory not created");
        }
    }

    // frob:ticket 01MB83A9MGEVBB3PX8F7X5PFKF
    fn write_key(&self) {
        if let Err(e) = std::fs::write(&self.path, &self.key) {
            tracing::debug!(error = %e, "reindex memo not written");
        }
    }
}

/// What a reindex would change on the ticket branch.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReindexPlan {
    /// Ticket files that move.
    pub moves: Vec<Move>,
    /// Every file the reindex commit writes (`Some`) or deletes (`None`), in path order.
    pub changes: Vec<(String, Option<Vec<u8>>)>,
    /// Newest event ULID the run saw.
    pub as_of: Option<String>,
}

impl ReindexPlan {
    /// The plan as a capped, stable diff: one `move`, `add`, `change` or `delete` line per file.
    #[must_use]
    pub fn diff(&self, cap: usize) -> String {
        let moved: BTreeSet<&str> = self
            .moves
            .iter()
            .flat_map(|m| [m.from.as_str(), m.to.as_str()])
            .collect();
        let mut lines: Vec<String> = self
            .moves
            .iter()
            .map(|m| format!("move {} -> {}", m.from, m.to))
            .collect();
        for (path, bytes) in &self.changes {
            if !moved.contains(path.as_str()) {
                let verb = if bytes.is_none() { "delete" } else { "write" };
                lines.push(format!("{verb} {path}"));
            }
        }
        let extra = lines.len().saturating_sub(cap);
        lines.truncate(cap);
        if extra > 0 {
            lines.push(format!("... and {extra} more"));
        }
        lines.join("\n")
    }
}

fn dedup(mut v: Vec<String>) -> Vec<String> {
    let mut seen = BTreeSet::new();
    v.retain(|s| seen.insert(s.clone()));
    v
}

/// Whether `name` is a settable list field (scope, labels, aliases).
fn is_list_field(name: &str) -> bool {
    field(name).is_some_and(|d| d.settable && matches!(d.kind, FieldKind::List))
}

/// Whether a TOML value is an empty array.
fn is_empty_list(v: &toml::Value) -> bool {
    v.as_array().is_some_and(Vec::is_empty)
}

/// Most globs a ticket scope may hold; a runaway per-file widen loop hits this instead of the history.
pub const MAX_SCOPE_GLOBS: usize = 64;

/// Why a scope glob is refused, or `None` when it is a repo-relative glob that stays inside the repo.
fn scope_glob_problem(glob: &str) -> Option<&'static str> {
    let b = glob.as_bytes();
    if glob.trim().is_empty() {
        Some("is empty")
    } else if glob.starts_with('/') || glob.starts_with('\\') {
        Some("is an absolute path")
    } else if b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':' {
        Some("is a drive path")
    } else if glob.split(['/', '\\']).any(|c| c == "..") {
        Some("climbs out of the repo with `..`")
    } else {
        None
    }
}

/// Add and remove entries of list field `name` on `work`; the field change when the list differs.
// frob:ticket 01M9PZC2W5VR1X4F44CRQAG5JS
fn edit_list(
    work: &mut Ticket,
    name: &str,
    add: &[String],
    remove: &[String],
) -> Result<Option<FieldChange>> {
    if add.is_empty() && remove.is_empty() {
        return Ok(None);
    }
    if name == "scope" {
        for a in add {
            if let Some(why) = scope_glob_problem(a) {
                return Err(LedgerError::invalid(format!(
                    "scope glob `{a}` {why}; a scope is a repo-relative glob such as `crates/**`"
                )));
            }
        }
    }
    let old = get_field(work, name);
    let mut list = match &old {
        Some(toml::Value::Array(a)) => a.clone(),
        _ => Vec::new(),
    };
    list.retain(|v| v.as_str().is_none_or(|x| !remove.iter().any(|r| r == x)));
    for a in add {
        if !list.iter().any(|v| v.as_str() == Some(a.as_str())) {
            list.push(toml::Value::String(a.clone()));
        }
    }
    if name == "scope" && list.len() > MAX_SCOPE_GLOBS {
        tracing::warn!(count = list.len(), "scope edit refused: over the glob cap");
        return Err(LedgerError::invalid(format!(
            "scope would hold {} globs, over the cap of {MAX_SCOPE_GLOBS}; use a directory glob (for example `changelog.d/<id>.*`) instead of one entry per file",
            list.len()
        )));
    }
    let new = (!list.is_empty()).then_some(toml::Value::Array(list));
    if new == old {
        return Ok(None);
    }
    set_field(work, name, new.as_ref()).map_err(LedgerError::invalid)?;
    Ok(Some(FieldChange {
        field: name.to_owned(),
        old,
        new,
        reason: None,
        moved: None,
    }))
}

/// Apply the acceptance edits of `patch` to `work`; the field change (with its index map) when the list differs.
///
/// Positions in `remove_acceptance` refer to the list as it stands before this
/// patch. Order: clear or remove first, then append (so one command can replace a
/// criterion); an added text already present, or repeated, is a no-op.
fn edit_acceptance(work: &mut Ticket, patch: &Patch) -> Result<Option<FieldChange>> {
    if patch.add_acceptance.is_empty()
        && patch.remove_acceptance.is_empty()
        && !patch.clear_acceptance
    {
        return Ok(None);
    }
    let old: Vec<String> = work
        .front
        .acceptance
        .iter()
        .map(|a| a.text.clone())
        .collect();
    if let Some(bad) = patch
        .remove_acceptance
        .iter()
        .find(|n| **n == 0 || **n > old.len())
    {
        return Err(LedgerError::invalid(format!(
            "--remove-acceptance {bad}: the ticket has {} acceptance criteria (1-based, as `ticket show` numbers them)",
            old.len()
        )));
    }
    if let Some(blank) = patch.add_acceptance.iter().find(|t| t.trim().is_empty()) {
        return Err(LedgerError::invalid(format!(
            "--add-acceptance needs non-empty text, got `{blank}`"
        )));
    }
    let mut list: Vec<String> = Vec::new();
    let mut moved = vec![0_usize; old.len()];
    for (i, text) in old.iter().enumerate() {
        if patch.clear_acceptance || patch.remove_acceptance.contains(&(i + 1)) {
            continue;
        }
        list.push(text.clone());
        moved[i] = list.len();
    }
    for text in &patch.add_acceptance {
        if !list.contains(text) {
            list.push(text.clone());
        }
    }
    if list == old {
        return Ok(None);
    }
    let as_value = |v: &[String]| {
        (!v.is_empty())
            .then(|| toml::Value::Array(v.iter().cloned().map(toml::Value::String).collect()))
    };
    let new = as_value(&list);
    set_acceptance(work, new.as_ref()).map_err(LedgerError::invalid)?;
    Ok(Some(FieldChange {
        field: "acceptance".to_owned(),
        old: as_value(&old),
        new,
        reason: patch.reason.clone(),
        moved: Some(moved),
    }))
}
