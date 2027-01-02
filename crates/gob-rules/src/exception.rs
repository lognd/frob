//! Exception data types and matching (directive parsing and the EXC rules stay with the product).

use std::ops::Range;

use gob_text::FileInterner;
use serde::{Deserialize, Serialize};

use crate::finding::Finding;
use crate::id::RuleId;

/// The four exception kinds from the exceptions design.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExceptionKind {
    /// Does not apply here by design; permanent.
    Accept,
    /// Real debt paid by a ticket.
    Defer,
    /// Quick fix that must be revisited; hard expiry.
    Hotfix,
    /// Mass legacy findings admitted at rule introduction.
    Baseline,
}

/// A recorded exception to one rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Exception {
    /// Which kind of exception this is.
    pub kind: ExceptionKind,
    /// The rule excepted.
    pub rule: RuleId,
    /// Why; vetted by `check_reason`.
    pub reason: String,
    /// Ticket that pays the debt, when the kind needs one.
    pub ticket: Option<String>,
    /// Optional ISO date (`YYYY-MM-DD`) after which the exception lapses.
    pub until: Option<String>,
}

/// An exception together with where it applies in the repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundException {
    /// The exception itself.
    pub exception: Exception,
    /// Repo-relative path the exception applies to.
    pub path: String,
    /// Byte range inside `path`; `None` means the whole file.
    pub range: Option<Range<usize>>,
    /// The anchor of the one `where`-claim member this exception names (`claim/C[X, Y]`); `None` for every other exception.
    /// A member exception covers a finding only when that finding is of exactly this member, so it never silences more
    /// than it names (every member finding of a claim shares the claim's span).
    pub member: Option<String>,
}

impl BoundException {
    /// True when `f` is of this exception's rule and lies inside its binding.
    pub fn covers(&self, f: &Finding, ctx: &ExceptionCtx<'_>) -> bool {
        if f.rule != self.exception.rule {
            return false;
        }
        // frob:ticket 01MB9N5HT87Y0KBT2XFQ21BWS3
        // Fail closed: a member exception covers only a finding that names that same member.
        if let Some(want) = &self.member
            && f.member.as_ref().map(|m| m.anchor.as_str()) != Some(want.as_str())
        {
            return false;
        }
        let Some(span) = f.span else {
            return false;
        };
        if ctx.files.path(span.file) != Some(self.path.as_str()) {
            return false;
        }
        let start = to_usize(u32::from(span.range.start()));
        let end = to_usize(u32::from(span.range.end()));
        self.range.as_ref().is_none_or(|r| {
            if is_clone_block_rule(f.rule.as_str()) {
                // frob:ticket 01M9W2VQGYSXW94JAV0CKHG3S2
                // A clone block can start in one declaration and run into the next, so an
                // accept on any line the block touches covers it.
                start < r.end && r.start < end.max(start + 1)
            } else {
                r.start <= start && end <= r.end
            }
        })
    }

    /// Size of the bound region, for choosing the tightest cover.
    pub fn width(&self) -> usize {
        self.range.as_ref().map_or(usize::MAX, |r| r.end - r.start)
    }
}

/// True for the rules whose finding spans a copied block (`DUP001`, `DUP002`), where an exception covers by overlap.
fn is_clone_block_rule(rule: &str) -> bool {
    matches!(rule, "DUP001" | "DUP002")
}

fn to_usize(n: u32) -> usize {
    usize::try_from(n).unwrap_or(usize::MAX)
}

/// What exception matching needs to know about the repository.
#[derive(Debug, Clone, Copy)]
pub struct ExceptionCtx<'a> {
    /// Resolves the file ids inside finding spans to paths.
    pub files: &'a FileInterner,
}

/// What applying exceptions decided.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    /// Findings left standing.
    pub findings: Vec<Finding>,
    /// Suppressed findings with the exception that suppressed each.
    pub suppressed: Vec<(Finding, Exception)>,
}

// frob:doc docs/design/shared/rules.md#10-exceptions-waivers-debt-quick-fixes-and-permanent-decisions
/// Split `findings` into those left standing and those a bound exception covers.
///
/// A finding is covered by the tightest exception of its rule whose binding
/// contains its span; spanless findings are never covered. Input order is kept
/// in both halves.
pub fn apply_exceptions(
    findings: Vec<Finding>,
    exceptions: &[BoundException],
    ctx: &ExceptionCtx<'_>,
) -> Resolved {
    let mut kept = Vec::new();
    let mut suppressed = Vec::new();
    for f in findings {
        let best = exceptions
            .iter()
            .filter(|b| b.covers(&f, ctx))
            .min_by_key(|b| b.width());
        match best {
            Some(b) => {
                tracing::debug!(rule = %f.rule, path = %b.path, kind = ?b.exception.kind, "finding suppressed by exception");
                suppressed.push((f, b.exception.clone()));
            }
            None => kept.push(f),
        }
    }
    tracing::debug!(
        kept = kept.len(),
        suppressed = suppressed.len(),
        "exceptions applied"
    );
    Resolved {
        findings: kept,
        suppressed,
    }
}

#[cfg(test)]
mod tests {
    use gob_text::{Span, TextRange, TextSize};

    use super::*;
    use crate::meta::Severity;

    fn finding(files: &mut FileInterner, path: &str, start: u32, end: u32) -> Finding {
        let span = Span::new(
            files.intern(path),
            TextRange::new(TextSize::new(start), TextSize::new(end)),
        );
        Finding::new(
            "COV001".parse().unwrap(),
            Severity::Error,
            Some(span),
            "m",
            path,
        )
    }

    fn bound(path: &str, range: Option<Range<usize>>) -> BoundException {
        BoundException {
            exception: Exception {
                kind: ExceptionKind::Accept,
                rule: "COV001".parse().unwrap(),
                reason: "generated code".into(),
                ticket: None,
                until: None,
            },
            path: path.into(),
            range,
            member: None,
        }
    }

    /// Whether an accept of `rule` bound to `range` covers a finding of `rule` over bytes 10..40 of a.rs.
    fn accept_covers_block(rule: &str, range: Range<usize>) -> bool {
        let mut files = FileInterner::new();
        let mut block = finding(&mut files, "a.rs", 10, 40);
        block.rule = rule.parse().unwrap();
        let mut accept = bound("a.rs", Some(range));
        accept.exception.rule = rule.parse().unwrap();
        accept.covers(&block, &ExceptionCtx { files: &files })
    }

    // frob:tests crates/gob-rules/src/exception.rs::apply_exceptions
    #[test]
    fn covered_findings_are_suppressed_and_the_rest_stand() {
        let mut files = FileInterner::new();
        let inside = finding(&mut files, "a.rs", 10, 20);
        let outside = finding(&mut files, "a.rs", 50, 60);
        let other_file = finding(&mut files, "b.rs", 10, 20);
        let spanless = Finding::new("COV001".parse().unwrap(), Severity::Error, None, "m", "x");
        let ctx = ExceptionCtx { files: &files };
        let r = apply_exceptions(
            vec![
                inside.clone(),
                outside.clone(),
                other_file.clone(),
                spanless.clone(),
            ],
            &[bound("a.rs", Some(0..30))],
            &ctx,
        );
        assert_eq!(r.suppressed.len(), 1);
        assert_eq!(r.suppressed[0].0, inside);
        assert_eq!(r.findings, vec![outside, other_file, spanless]);
    }

    // frob:ticket 01M9W2VQGYSXW94JAV0CKHG3S2
    // frob:tests crates/gob-rules/src/exception.rs::BoundException.covers
    #[test]
    fn an_accept_overlapping_a_clone_blocks_tail_covers_it() {
        assert!(
            accept_covers_block("DUP002", 35..60),
            "the accept overlaps the tail"
        );
    }

    // frob:ticket 01M9W2VQGYSXW94JAV0CKHG3S2
    // frob:tests crates/gob-rules/src/exception.rs::BoundException.covers
    #[test]
    fn an_accept_past_a_clone_block_does_not_cover_it() {
        assert!(
            !accept_covers_block("DUP002", 40..60),
            "an accept past the block does not"
        );
    }

    // frob:ticket 01M9W2VQGYSXW94JAV0CKHG3S2
    // frob:tests crates/gob-rules/src/exception.rs::BoundException.covers
    #[test]
    fn other_rules_still_need_the_whole_finding_inside_the_binding() {
        assert!(!accept_covers_block("COV001", 35..60));
    }

    /// A member-bound exception on `claim/c[x, y]` and the finding of `member` (or none) it is tried against.
    fn member_covers(member: Option<&str>) -> bool {
        let mut files = FileInterner::new();
        let f = finding(&mut files, "a.rs", 10, 20);
        let f = match member {
            Some(m) => f.with_member("claim/c", m, None),
            None => f,
        };
        let mut exc = bound("a.rs", Some(0..30));
        exc.member = Some("claim/c[x, y]".into());
        exc.covers(&f, &ExceptionCtx { files: &files })
    }

    // frob:ticket 01MB9N5HT87Y0KBT2XFQ21BWS3
    // frob:tests crates/gob-rules/src/exception.rs::BoundException.covers
    #[test]
    fn a_member_exception_covers_its_own_member_finding() {
        assert!(member_covers(Some("claim/c[x, y]")));
    }

    // frob:ticket 01MB9N5HT87Y0KBT2XFQ21BWS3
    // frob:tests crates/gob-rules/src/exception.rs::BoundException.covers
    #[test]
    fn a_member_exception_leaves_another_member_in_force() {
        assert!(!member_covers(Some("claim/c[x, z]")));
    }

    // frob:ticket 01MB9N5HT87Y0KBT2XFQ21BWS3
    // frob:tests crates/gob-rules/src/exception.rs::BoundException.covers
    #[test]
    fn a_member_exception_leaves_a_finding_naming_no_member() {
        assert!(!member_covers(None));
    }

    #[test]
    fn the_tightest_binding_wins_and_a_file_binding_covers_everything() {
        let mut files = FileInterner::new();
        let f = finding(&mut files, "a.rs", 10, 20);
        let ctx = ExceptionCtx { files: &files };
        let mut narrow = bound("a.rs", Some(5..25));
        narrow.exception.reason = "narrow one".into();
        let wide = bound("a.rs", None);
        let r = apply_exceptions(vec![f], &[wide, narrow], &ctx);
        assert_eq!(r.suppressed[0].1.reason, "narrow one");
    }
}
