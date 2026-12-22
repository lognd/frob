//! GRL029: a machine fix that is not linear, or two machine fixes that overlap
//! (docs/design/shared/grl-v2/03-core.md section 5.2, rules 1 and 2).
//!
//! Only `[machine]` fixes are applied as a batch, so only they can clash. Two of them clash for
//! certain when they edit the same place of the same variable (both rewrite or delete it, both
//! insert before it, or both insert after it) with different text; the runtime batch would reject
//! the later one. A replacement is linear when it uses each captured metavariable at most once.
//! Overlap between fixes of different variables depends on the matched nodes and stays a runtime
//! check (`gob_plan::exec::fix_batch`).

// frob:ticket 01MADZH0ZFZ73REJBQZ536FA8X
use std::collections::BTreeMap;

use gob_text::Span;

use super::{Code, Diagnostic};
use crate::grl::ast::{ApplicabilityKind, ClauseKind, Fix, FixKind, Placement, Rule};

/// Where a fix edits, relative to its target variable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Place {
    /// The whole target (replace or delete).
    Over,
    /// The point before the target.
    Before,
    /// The point after the target.
    After,
}

/// The fixes seen so far per (target, place): their spans and replacement text.
type Seen<'a> = BTreeMap<(&'a str, Place), Vec<(Span, Option<&'a str>)>>;

/// The place and replacement text (`None` for a delete) of a machine fix, with its target name.
// frob:ticket 01MADZH0ZFZ73REJBQZ536FA8X
fn edit_of(fix: &Fix) -> Option<(&str, Place, Option<&str>)> {
    if fix.applicability.map(|a| a.kind) != Some(ApplicabilityKind::Machine) {
        return None;
    }
    match &fix.kind {
        FixKind::Replace {
            placement,
            target,
            with,
            ..
        } => {
            let place = match placement {
                None => Place::Over,
                Some(Placement::Before) => Place::Before,
                Some(Placement::After) => Place::After,
            };
            Some((&target.text, place, Some(&with.text)))
        }
        FixKind::Delete { target } => Some((&target.text, Place::Over, None)),
        FixKind::Host { .. } | FixKind::Manual { .. } => None,
    }
}

/// Check one rule's machine fixes; diagnostics are in source order.
// frob:ticket 01MADZH0ZFZ73REJBQZ536FA8X
pub(super) fn check_rule(rule: &Rule) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let mut seen: Seen<'_> = BTreeMap::new();
    for cl in &rule.clauses {
        let ClauseKind::Fix(fix) = &cl.node else {
            continue;
        };
        let Some((target, place, text)) = edit_of(fix) else {
            continue;
        };
        if let FixKind::Replace { with, .. } = &fix.kind {
            out.extend(repeated(with, cl.span));
        }
        let earlier = seen.entry((target, place)).or_default();
        if let Some((first, _)) = earlier.iter().find(|(_, t)| *t != text) {
            out.push(
                Diagnostic::new(
                    Code::Grl029,
                    "this fix overlaps an earlier fix of the same rule",
                    cl.span,
                    format!("also edits `{target}` in the same place"),
                )
                .with_secondary(*first, "the earlier fix")
                .with_note(
                    "two machine fixes that edit the same place are a critical pair: the batch applies one and rejects the other",
                )
                .with_help(
                    "merge them into one fix, or mark one `[maybe-incorrect]` so it is shown and not applied",
                ),
            );
        }
        earlier.push((cl.span, text));
    }
    tracing::debug!(rule = %rule.id.text, diagnostics = out.len(), "checked fix linearity and overlap");
    out
}

/// GRL029 for a replacement that writes one named metavariable twice.
// frob:ticket 01MADZH0ZFZ73REJBQZ536FA8X
fn repeated(with: &crate::grl::Snippet, fix_span: Span) -> Option<Diagnostic> {
    let mut first: BTreeMap<&str, Span> = BTreeMap::new();
    for mv in &with.metavars {
        let Some(name) = mv.name.as_deref() else {
            continue;
        };
        if let Some(prior) = first.get(name) {
            return Some(
                Diagnostic::new(
                    Code::Grl029,
                    format!("this fix is not linear: `${name}` is used twice"),
                    mv.span,
                    "the second use",
                )
                .with_secondary(*prior, "the first use")
                .with_secondary(fix_span, "in this fix")
                .with_note("a machine fix may use each captured part at most once")
                .with_help(
                    "use it once, or mark the fix `[maybe-incorrect]` so it is shown and not applied",
                ),
            );
        }
        first.insert(name, mv.span);
    }
    None
}
