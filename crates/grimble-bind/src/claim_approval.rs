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

// frob:ticket 01MA79RCS13FD7WCKEPH8YKKX2

use std::collections::{BTreeMap, BTreeSet};

use crate::flow_approval::{Judge, Kind, Pending, row_live};
use crate::model::{Entity, Model, SurvivesClaim};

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
    let mut out = Vec::new();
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
