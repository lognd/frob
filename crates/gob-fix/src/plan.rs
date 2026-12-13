//! Edits, fixes, tiers and the deterministic overlap-resolving planner.

use std::collections::{BTreeMap, HashMap};

use gob_rules::Applicability;

/// One byte-range replacement in one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edit {
    /// Path of the file the edit applies to.
    pub path: String,
    /// First byte replaced.
    pub start: usize,
    /// One past the last byte replaced (`start == end` is a pure insertion).
    pub end: usize,
    /// Text written in place of the range.
    pub replacement: String,
}

impl Edit {
    /// Whether this edit's span intersects `other`'s in the same file.
    #[must_use]
    pub fn overlaps(&self, other: &Edit) -> bool {
        self.path == other.path && spans_overlap((self.start, self.end), (other.start, other.end))
    }
}

/// Whether two `(start, end)` spans intersect; two insertions at one point do too.
const fn spans_overlap(a: (usize, usize), b: (usize, usize)) -> bool {
    (a.0 < b.1 && b.0 < a.1) || (a.0 == a.1 && b.0 == b.1 && a.0 == b.0)
}

/// A rule's proposed change: one or more edits applied together or not at all.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fix {
    /// Id of the rule that proposed the fix.
    pub rule: String,
    /// Human title of the fix.
    pub title: String,
    /// How far the fix can be trusted without a human.
    pub applicability: Applicability,
    /// The edits that make up the fix.
    pub edits: Vec<Edit>,
}

/// Which applicability tiers a run may apply (A is the safest).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tier {
    /// Tier A: machine-applicable fixes only.
    A,
    /// Tier B: A plus maybe-incorrect fixes.
    B,
    /// Tier C: B plus fixes that still carry placeholders.
    C,
}

impl Tier {
    /// Whether a fix of `applicability` may be applied at this tier.
    #[must_use]
    pub const fn admits(self, applicability: Applicability) -> bool {
        match applicability {
            Applicability::Machine => true,
            Applicability::MaybeIncorrect => matches!(self, Self::B | Self::C),
            Applicability::HasPlaceholders => matches!(self, Self::C),
            Applicability::Manual => false,
        }
    }
}

/// Why a fix did not make it into the plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DropReason {
    /// An edit overlapped an earlier accepted fix.
    Overlap {
        /// Rule of the fix that won the span.
        winner_rule: String,
        /// The loser's conflicting edit.
        edit: Edit,
    },
    /// An edit has start after end, or the fix's own edits overlap each other.
    Invalid,
    /// The applicability is above the requested tier, or has no edits.
    Tier,
}

/// A fix the planner refused, with the rule and span that explain it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dropped {
    /// The dropped fix.
    pub fix: Fix,
    /// Why it was dropped.
    pub reason: DropReason,
}

/// The accepted fixes (deterministic order) and everything dropped.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Plan {
    /// Fixes to apply, ordered by first edit position.
    pub accepted: Vec<Fix>,
    /// Fixes refused, in planning order.
    pub dropped: Vec<Dropped>,
}

fn sort_key(f: &Fix) -> (String, usize, usize, String, String) {
    let first = f
        .edits
        .iter()
        .min_by_key(|e| (e.path.as_str(), e.start, e.end));
    let (path, start, end) =
        first.map_or((String::new(), 0, 0), |e| (e.path.clone(), e.start, e.end));
    (path, start, end, f.rule.clone(), f.title.clone())
}

fn self_consistent(f: &Fix) -> bool {
    f.edits.iter().all(|e| e.start <= e.end)
        && f.edits
            .iter()
            .enumerate()
            .all(|(i, a)| f.edits[i + 1..].iter().all(|b| !a.overlaps(b)))
}

/// Spans of the accepted fixes' edits per file, keyed `(start, end)` to the accepted fix's index.
/// Accepted edits never overlap one another, so a lookup walks back from the new edit's end and
/// stops at the first span that finishes before the new edit starts.
type Accepted = HashMap<String, BTreeMap<(usize, usize), usize>>;

// frob:ticket 01M9Q0YVZVHXYD13W9H8T96GM1
/// The index of the earliest accepted fix holding an edit that overlaps `e`.
fn first_overlapped(accepted: &Accepted, e: &Edit) -> Option<usize> {
    let spans = accepted.get(&e.path)?;
    spans
        .range(..=(e.end, usize::MAX))
        .rev()
        .take_while(|((_, end), _)| *end >= e.start)
        .filter(|((start, end), _)| spans_overlap((*start, *end), (e.start, e.end)))
        .map(|(_, idx)| *idx)
        .min()
}

// frob:ticket 01M9Q0YVZVHXYD13W9H8T96GM1
/// Choose the fixes to apply: earlier span wins, losers are returned with rule and span.
#[must_use]
pub fn plan(fixes: Vec<Fix>, tier: Tier) -> Plan {
    let mut fixes = fixes;
    fixes.sort_by_cached_key(sort_key);
    let mut out = Plan::default();
    let mut spans = Accepted::new();
    for fix in fixes {
        let reason = if fix.edits.is_empty() || !tier.admits(fix.applicability) {
            Some(DropReason::Tier)
        } else if !self_consistent(&fix) {
            Some(DropReason::Invalid)
        } else {
            fix.edits.iter().find_map(|e| {
                first_overlapped(&spans, e).map(|w| DropReason::Overlap {
                    winner_rule: out.accepted[w].rule.clone(),
                    edit: e.clone(),
                })
            })
        };
        if let Some(reason) = reason {
            tracing::info!(rule = %fix.rule, ?reason, "fix dropped from plan");
            out.dropped.push(Dropped { fix, reason });
        } else {
            tracing::debug!(rule = %fix.rule, edits = fix.edits.len(), "fix accepted");
            for e in &fix.edits {
                spans
                    .entry(e.path.clone())
                    .or_default()
                    .insert((e.start, e.end), out.accepted.len());
            }
            out.accepted.push(fix);
        }
    }
    out
}
