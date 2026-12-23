//! VMOD023 `link-invalid` (links.md 4.2, 5.3, 11 K2 and K3).
//!
//! A `link` declares an edge the call graph cannot see. It is an assumption, so it needs a live
//! approval of class `link`, tier `review`, which its author never gives (independent-approval.md
//! 4). Reasons built here:
//!
//! - `unapproved`: no live `[[approval]]` row of class `link` names the link's identity
//!   `(mechanism, from, to, key)` at the fingerprint now. The link is inert for evidence.
//! - `end-not-product`: an end names test code (`gob_symbols::is_test_path`).
//!
//! Not built yet: the reasons that read the code (`unfounded`, `dead-site`, `site-ambiguous`,
//! `redundant`, `loop`, `key-mismatch`, `not-an-edge`, `unused`), the site fingerprint of `to`'s
//! decorators and the `stale` it gives, expiry, and the derived sorries.

// frob:ticket 01MAJ03C38V4WJJQPXNN8GG3Y7

use gob_rules::Severity;
use grimble_model::ast::EntityKind;

use crate::eval::Output;
use crate::flow_approval::{Judge, row_live_of};
use crate::model::{Entity, Model};

/// The approval class of a link.
pub const CLASS: &str = "link";

/// The links of the model that have a mechanism.
// frob:ticket 01MAJ03C38V4WJJQPXNN8GG3Y7
fn links(model: &Model) -> impl Iterator<Item = &Entity> {
    model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Link && e.link.is_some())
}

/// Why VMOD023 has no subject, or `None` when the model declares a `link`.
// frob:ticket 01MAJ03C38V4WJJQPXNN8GG3Y7
#[must_use]
pub fn vmod023_inapplicable(model: &Model) -> Option<&'static str> {
    links(model)
        .next()
        .is_none()
        .then_some("no `link` is declared")
}

/// The `link` rows of the lock.
// frob:ticket 01MAJ03C38V4WJJQPXNN8GG3Y7
#[must_use]
pub fn rows(lock: Option<&gob_lock::LockFile>) -> Vec<gob_lock::ApprovalEntry> {
    lock.map(|l| {
        l.approvals
            .iter()
            .filter(|r| r.class == CLASS)
            .cloned()
            .collect()
    })
    .unwrap_or_default()
}

/// The file part of a selector text (`api/x.py::debit` is `api/x.py`).
fn path_of(selector: &str) -> &str {
    selector.split("::").next().unwrap_or(selector)
}

/// Evaluate VMOD023 over every declared link.
// frob:ticket 01MAJ03C38V4WJJQPXNN8GG3Y7
pub(crate) fn evaluate(
    model: &Model,
    rows: &[gob_lock::ApprovalEntry],
    judge: &Judge,
    out: &mut Output,
) {
    for e in links(model) {
        let Some(l) = e.link.as_ref() else { continue };
        out.count("VMOD023", 1);
        let site = Some((e.file.as_str(), (e.span.start, e.span.end)));
        for (end, text) in [("from", &l.from), ("to", &l.to)] {
            if !text.is_empty() && gob_symbols::is_test_path(path_of(text)) {
                out.fire(
                    "VMOD023",
                    Severity::Error,
                    format!(
                        "`{}`: end-not-product, `{end}` names test code `{text}`; a link relates product units",
                        e.anchor
                    ),
                    &e.anchor,
                    site,
                );
            }
        }
        let (subject, fingerprint) = (l.subject(), l.fingerprint());
        if !rows
            .iter()
            .any(|r| row_live_of(CLASS, r, &subject, &fingerprint, judge))
        {
            out.fire(
                "VMOD023",
                Severity::Error,
                format!(
                    "`{}`: unapproved, no live `link` approval names {subject}; until a reviewer other than the author approves it the link carries no evidence",
                    e.anchor
                ),
                &e.anchor,
                site,
            );
        }
    }
}
