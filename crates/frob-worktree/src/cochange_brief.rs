//! The co-change briefing line of `frob work` (J15, decision M58): the units that usually change together with the
//! ones a ticket's scope names, read from git history. It is a briefing only and never a gate: a missing or
//! shallow history, or any git failure, yields no line.
//!
//! The decisions are pure over a transaction window; only [`briefing`] reads git. The measures are those of
//! `docs/design/shared/smell-litmus-research.md` section 3.9: support `s` (transactions touching both units) at
//! least [`MIN_SUPPORT`] and confidence `c(A to B) = s / n_A` at least one half.

// frob:ticket 01MB9EGEA7RMYP5A0836RJFM02

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use gob_git::{HistoryOpts, HistoryWindow, Transaction};

/// Transactions two units must share before the pair is named.
pub const MIN_SUPPORT: usize = 10;

/// Partner lines shown before the rest are summarised.
const MAX_LINES: usize = 5;

/// One co-change partner of a scope unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Partner {
    /// The unit the ticket scope names.
    pub unit: String,
    /// The unit that changes with it.
    pub partner: String,
    /// Transactions touching both.
    pub shared: usize,
    /// Transactions touching `unit`.
    pub of: usize,
}

// frob:ticket 01MB9EGEA7RMYP5A0836RJFM02
/// The unit a repo-relative path belongs to: `crates/NAME`, else its top-level directory; none for a root file or a wildcard.
fn unit_of(path: &str) -> Option<String> {
    let mut parts = path.split('/');
    let first = parts.next().filter(|s| !s.is_empty() && !has_glob(s))?;
    let second = parts.next();
    match (first, second) {
        ("crates", Some(name)) if !name.is_empty() && !has_glob(name) => {
            parts.next()?;
            Some(format!("crates/{name}"))
        }
        (_, Some(_)) if first != "crates" => Some(first.to_owned()),
        _ => None,
    }
}

/// True when the segment holds a glob metacharacter.
fn has_glob(s: &str) -> bool {
    s.contains(['*', '?', '[', '{'])
}

// frob:ticket 01MB9EGEA7RMYP5A0836RJFM02
/// The units a ticket scope names (a scope entry that is a wildcard at the unit level or a root file names none).
#[must_use]
pub fn scope_units(scope: &[String]) -> BTreeSet<String> {
    scope
        .iter()
        .map(|s| s.trim_start_matches("./"))
        .filter_map(|s| {
            let t = s.trim_end_matches('/');
            // A bare directory (`docs`, `crates/a`) names its unit too; a root file (`README.md`) names none.
            let bare = !t
                .rsplit('/')
                .next()
                .is_some_and(|l| l.contains('.') || has_glob(l));
            unit_of(t).or_else(|| bare.then(|| unit_of(&format!("{t}/x"))).flatten())
        })
        .collect()
}

// frob:ticket 01MB9EGEA7RMYP5A0836RJFM02
/// The partners of `units` over `txs`: `s >= MIN_SUPPORT` and `c(unit to partner) >= 0.5`, most confident first.
///
/// A partner that is itself one of `units` is skipped.
#[must_use]
pub fn partners(txs: &[Transaction], units: &BTreeSet<String>) -> Vec<Partner> {
    let mut of: BTreeMap<&str, usize> = BTreeMap::new();
    let mut with: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    for tx in txs {
        for a in tx.units.iter().filter(|u| units.contains(*u)) {
            *of.entry(a).or_default() += 1;
            for b in tx.units.iter().filter(|b| *b != a && !units.contains(*b)) {
                *with.entry((a, b)).or_default() += 1;
            }
        }
    }
    let mut out: Vec<Partner> = with
        .into_iter()
        .filter(|&((a, _), s)| s >= MIN_SUPPORT && s * 2 >= of[a])
        .map(|((a, b), s)| Partner {
            unit: a.to_owned(),
            partner: b.to_owned(),
            shared: s,
            of: of[a],
        })
        .collect();
    out.sort_by(|x, y| {
        // Larger confidence first: compare shared/of as cross products.
        (y.shared * x.of)
            .cmp(&(x.shared * y.of))
            .then(y.shared.cmp(&x.shared))
            .then_with(|| (&x.unit, &x.partner).cmp(&(&y.unit, &y.partner)))
    });
    out
}

// frob:ticket 01MB9EGEA7RMYP5A0836RJFM02
/// The briefing lines for `partners` (none when there are none).
#[must_use]
pub fn lines(found: &[Partner]) -> Vec<String> {
    if found.is_empty() {
        return Vec::new();
    }
    let mut out: Vec<String> = found
        .iter()
        .take(MAX_LINES)
        .map(|p| {
            format!(
                "{} usually changes with {} ({} of {} transactions, {} percent); check whether this ticket's scope or tests need it",
                p.unit,
                p.partner,
                p.shared,
                p.of,
                p.shared * 100 / p.of.max(1)
            )
        })
        .collect();
    if found.len() > MAX_LINES {
        out.push(format!("... and {} more", found.len() - MAX_LINES));
    }
    out.push(
        "co-change is a briefing, never a gate; `frob refactor list --cochange` lists every pair and `grimble explain HIST001` covers hidden coupling between model nodes"
            .to_owned(),
    );
    out
}

// frob:ticket 01MB9EGEA7RMYP5A0836RJFM02
/// The co-change briefing for a ticket with this `scope`, read from the git history of the checkout at `root`.
///
/// Never fails: an empty scope, an unreadable or shallow history yields no lines.
#[must_use]
pub fn briefing(root: &Path, scope: &[String]) -> Vec<String> {
    let units = scope_units(scope);
    if units.is_empty() {
        return Vec::new();
    }
    let Ok(repo) = gob_git::Repo::discover(root) else {
        return Vec::new();
    };
    let unit = |p: &str| unit_of(p);
    match repo.history_window(root, None, &HistoryOpts::default(), &unit) {
        Ok(HistoryWindow::Resolved { transactions, .. }) => lines(&partners(&transactions, &units)),
        Ok(HistoryWindow::Unresolved { reason }) => {
            tracing::debug!(reason, "co-change briefing skipped");
            Vec::new()
        }
        Err(e) => {
            tracing::debug!(error = %e, "co-change briefing skipped");
            Vec::new()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gob_git::TxKey;

    fn tx(n: usize, units: &[&str]) -> Transaction {
        Transaction {
            key: TxKey::Commit(format!("c{n}")),
            units: units.iter().map(|u| (*u).to_owned()).collect(),
            fix: false,
            conventional: false,
        }
    }

    fn many(count: usize, units: &[&str], from: usize) -> Vec<Transaction> {
        (from..from + count).map(|i| tx(i, units)).collect()
    }

    fn set(v: &[&str]) -> BTreeSet<String> {
        v.iter().map(|s| (*s).to_owned()).collect()
    }

    // frob:tests crates/frob-worktree/src/cochange_brief.rs::scope_units
    #[test]
    fn scope_globs_name_crates_and_top_level_directories() {
        let s = |v: &[&str]| v.iter().map(|x| (*x).to_owned()).collect::<Vec<_>>();
        assert_eq!(
            scope_units(&s(&[
                "crates/a/src/**",
                "crates/b/x.rs",
                "docs/**",
                "README.md"
            ])),
            set(&["crates/a", "crates/b", "docs"])
        );
        assert_eq!(
            scope_units(&s(&["crates/a", "crates/*/src", "**/x"])),
            set(&["crates/a"])
        );
        assert!(scope_units(&[]).is_empty());
    }

    /// `partners` of `crates/a` over `pair_count` a-and-b transactions then `solo_count` a-only ones.
    fn partners_of_a(pair_count: usize, solo_count: usize) -> Vec<Partner> {
        let mut t = many(pair_count, &["crates/a", "crates/b"], 0);
        t.extend(many(solo_count, &["crates/a"], pair_count));
        partners(&t, &set(&["crates/a"]))
    }

    // frob:ticket 01MBAAPF0YXKNCRW656SQ0TN34
    // frob:tests crates/frob-worktree/src/cochange_brief.rs::partners
    #[test]
    fn a_partner_at_support_ten_and_exactly_half_confidence_is_kept() {
        let got = partners_of_a(10, 10);
        assert_eq!(got.len(), 1, "{got:?}");
        assert_eq!(
            (got[0].shared, got[0].of),
            (10, 20),
            "c is exactly one half"
        );
    }

    // frob:ticket 01MBAAPF0YXKNCRW656SQ0TN34
    // frob:tests crates/frob-worktree/src/cochange_brief.rs::partners
    #[test]
    fn a_partner_with_support_nine_is_dropped() {
        assert!(partners_of_a(9, 1).is_empty(), "support 9");
    }

    // frob:ticket 01MBAAPF0YXKNCRW656SQ0TN34
    // frob:tests crates/frob-worktree/src/cochange_brief.rs::partners
    #[test]
    fn a_partner_just_under_half_confidence_is_dropped() {
        assert!(partners_of_a(10, 11).is_empty(), "c just under half");
    }

    // frob:tests crates/frob-worktree/src/cochange_brief.rs::partners
    #[test]
    fn a_partner_inside_the_scope_is_skipped_and_confidence_orders_the_rest() {
        let mut t = many(12, &["crates/a", "crates/b", "crates/c"], 0);
        t.extend(many(4, &["crates/a", "crates/c"], 12));
        let got = partners(&t, &set(&["crates/a", "crates/b"]));
        assert!(got.iter().all(|p| p.partner == "crates/c"), "{got:?}");
        let got = partners(&t, &set(&["crates/a"]));
        assert_eq!(got[0].partner, "crates/c", "100 percent before 75");
    }

    // frob:tests crates/frob-worktree/src/cochange_brief.rs::lines
    #[test]
    fn lines_name_the_partner_and_the_breadcrumb_and_cap_the_list() {
        assert!(lines(&[]).is_empty());
        let p = |n: usize| Partner {
            unit: "crates/a".into(),
            partner: format!("crates/p{n}"),
            shared: 14,
            of: 20,
        };
        let one = lines(&[p(1)]);
        assert!(one[0].contains(
            "crates/a usually changes with crates/p1 (14 of 20 transactions, 70 percent)"
        ));
        assert!(one.last().unwrap().contains("never a gate"));
        let many: Vec<Partner> = (0..7).map(p).collect();
        let l = lines(&many);
        assert_eq!(l.len(), MAX_LINES + 2);
        assert_eq!(l[MAX_LINES], "... and 2 more");
    }
}
