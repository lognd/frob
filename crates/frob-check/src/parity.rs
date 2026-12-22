//! Parity harness core (GRL v2 slice S7, `docs/design/shared/grl-v2/06-parity.md`): a native rule and
//! its GRL equivalent run over the same fixture files and their findings are diffed on `(rule, path, line)`.
//!
//! Both sides are normalized to [`Observed`]; message text is not compared. The native side is a closure
//! the caller supplies (it knows how to run its rule); the GRL side is [`grl_observed`], which compiles a
//! rule file and judges one source file exactly as `frob check` does for repository rules.
//!
//! Divergences are never silent: [`Parity::assert_agrees`] fails on any difference not named by a
//! [`Known`] entry, and fails on a [`Known`] entry that no longer differs (a fixed bug must delete its
//! entry). `Known` is the hook S8 replaces with the ticketed `parity-divergences.toml` ledger.
//!
//! Trust boundary: both sides share the parser and model extraction, so parity tests rule logic, not
//! the adapters.

// frob:ticket 01MADZH1J3NCN4NEJT4YQPMRNQ

use std::collections::BTreeSet;

use gob_plan::plan::Plan;
use gob_rules::Finding;
use gob_text::{FileInterner, LineIndex};

use crate::grl_rules::{GrlTable, compile, judge};

/// One finding reduced to what parity compares: rule id, path and 1-based line.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Observed {
    /// The rule id.
    pub rule: String,
    /// The file path as given to both sides.
    pub path: String,
    /// The 1-based line of the finding's span start; 0 when the finding has no located span.
    pub line: u32,
}

/// Which side reported a finding the other did not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Side {
    /// Only the native rule reported it.
    Native,
    /// Only the GRL rule reported it.
    Grl,
}

/// A divergence the owner has accepted: the hook for the S8 ledger (ticket, expiry come with S8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Known {
    /// The side that over-reports.
    pub side: Side,
    /// The finding only that side reports.
    pub observed: Observed,
    /// Why they differ, for the failure message.
    pub reason: &'static str,
}

/// The diff of one native run against one GRL run.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Parity {
    /// Findings both sides reported.
    pub agreed: Vec<Observed>,
    /// Findings only the native rule reported.
    pub native_only: Vec<Observed>,
    /// Findings only the GRL rule reported.
    pub grl_only: Vec<Observed>,
}

/// Findings reduced to [`Observed`], sorted and de-duplicated; a finding with no span has line 0.
// frob:ticket 01MADZH1J3NCN4NEJT4YQPMRNQ
#[must_use]
pub fn observe(
    findings: &[Finding],
    files: &FileInterner,
    texts: &[(&str, &str)],
) -> Vec<Observed> {
    let mut out: BTreeSet<Observed> = BTreeSet::new();
    for f in findings {
        let path = f
            .span
            .and_then(|s| files.path(s.file))
            .map(str::to_owned)
            .unwrap_or_default();
        let line = f
            .span
            .and_then(|s| {
                let text = texts.iter().find(|(p, _)| *p == path)?.1;
                let at = usize::try_from(u32::from(s.range.start())).ok()?;
                LineIndex::new(text).ok()?.try_line_at(at)
            })
            .unwrap_or(0);
        out.insert(Observed {
            rule: f.rule.as_str().to_owned(),
            path,
            line,
        });
    }
    out.into_iter().collect()
}

/// Run GRL rule file `rule_text` (named `rule_path`) over each of `files`, as `frob check` runs a
/// repository rule, keeping only findings of `rule`.
///
/// # Errors
/// The rule file does not compile, or has no rule `rule`.
// frob:ticket 01MADZH1J3NCN4NEJT4YQPMRNQ
pub fn grl_observed(
    rule: &str,
    rule_path: &str,
    rule_text: &str,
    files: &[(&str, &str)],
) -> Result<Vec<Observed>, String> {
    let cfg = GrlTable {
        enabled: true,
        paths: Vec::new(),
        disable: Vec::new(),
        only: Vec::new(),
    };
    let plans: Vec<Plan> = compile(rule_path, rule_text, &cfg)?
        .into_iter()
        .filter(|p| p.rule() == rule)
        .collect();
    if plans.is_empty() {
        return Err(format!("{rule_path} has no rule {rule}"));
    }
    let refs: Vec<&Plan> = plans.iter().collect();
    let mut interner = FileInterner::default();
    let mut found = Vec::new();
    for (path, text) in files {
        found.extend(judge(&refs, path, text, &mut interner));
    }
    Ok(observe(&found, &interner, files))
}

/// Diff two sorted observation lists.
// frob:ticket 01MADZH1J3NCN4NEJT4YQPMRNQ
#[must_use]
pub fn diff(native: &[Observed], grl: &[Observed]) -> Parity {
    let n: BTreeSet<&Observed> = native.iter().collect();
    let g: BTreeSet<&Observed> = grl.iter().collect();
    Parity {
        agreed: n.intersection(&g).map(|o| (*o).clone()).collect(),
        native_only: n.difference(&g).map(|o| (*o).clone()).collect(),
        grl_only: g.difference(&n).map(|o| (*o).clone()).collect(),
    }
}

impl Parity {
    /// Whether the two sides reported exactly the same findings.
    #[must_use]
    pub fn is_clean(&self) -> bool {
        self.native_only.is_empty() && self.grl_only.is_empty()
    }

    /// The failures once `known` divergences are set aside: an unlisted difference, and a listed one
    /// that no longer differs. Empty means parity holds.
    // frob:ticket 01MADZH1J3NCN4NEJT4YQPMRNQ
    #[must_use]
    pub fn failures(&self, known: &[Known]) -> Vec<String> {
        let mut out = Vec::new();
        let listed =
            |side: Side, o: &Observed| known.iter().any(|k| k.side == side && &k.observed == o);
        for o in &self.native_only {
            if !listed(Side::Native, o) {
                out.push(format!(
                    "only native reports {} {}:{}",
                    o.rule, o.path, o.line
                ));
            }
        }
        for o in &self.grl_only {
            if !listed(Side::Grl, o) {
                out.push(format!("only GRL reports {} {}:{}", o.rule, o.path, o.line));
            }
        }
        for k in known {
            let still = match k.side {
                Side::Native => self.native_only.contains(&k.observed),
                Side::Grl => self.grl_only.contains(&k.observed),
            };
            if !still {
                out.push(format!(
                    "stale known divergence ({}): {} {}:{} no longer differs; delete the entry",
                    k.reason, k.observed.rule, k.observed.path, k.observed.line
                ));
            }
        }
        out
    }

    /// Panic with every failure when parity does not hold modulo `known`.
    ///
    /// # Panics
    /// When [`Parity::failures`] is not empty.
    // frob:ticket 01MADZH1J3NCN4NEJT4YQPMRNQ
    pub fn assert_agrees(&self, known: &[Known]) {
        let failures = self.failures(known);
        assert!(
            failures.is_empty(),
            "parity failed:\n  {}",
            failures.join("\n  ")
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn o(line: u32) -> Observed {
        Observed {
            rule: "X001".to_owned(),
            path: "a.rs".to_owned(),
            line,
        }
    }

    // frob:tests crates/frob-check/src/parity.rs::diff
    #[test]
    fn diff_splits_agreed_and_one_sided_findings() {
        let p = diff(&[o(1), o(2)], &[o(2), o(3)]);
        assert_eq!(p.agreed, [o(2)]);
        assert_eq!(p.native_only, [o(1)]);
        assert_eq!(p.grl_only, [o(3)]);
        assert!(!p.is_clean());
    }

    // frob:tests crates/frob-check/src/parity.rs::failures
    #[test]
    fn a_known_divergence_is_excused_and_a_stale_one_fails() {
        let p = diff(&[o(1)], &[]);
        let known = Known {
            side: Side::Native,
            observed: o(1),
            reason: "native strips markers",
        };
        assert!(p.failures(std::slice::from_ref(&known)).is_empty());
        let fixed = diff(&[], &[]);
        let stale = fixed.failures(&[known]);
        assert_eq!(stale.len(), 1, "{stale:?}");
        assert!(stale[0].contains("stale"), "{stale:?}");
        assert_eq!(diff(&[o(1)], &[]).failures(&[]).len(), 1);
    }
}
