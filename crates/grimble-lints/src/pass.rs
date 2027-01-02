//! The PATH pass: scan the walked files and return every verdict as a [`PathFinding`].

// frob:ticket 01M59A2N1QCS2E5GPGD09V34R1

use std::collections::{BTreeMap, BTreeSet};

use gob_languages::Language;
use gob_rules::{Finding, RuleId, Severity, UnresolvedReason};
use gob_text::{FileInterner, Span, TextRange, TextSize};
use rayon::prelude::*;

use crate::path::{self, Kind, Options};

/// Rule id of the absolute host path rule.
pub const PATH001: &str = "PATH001";
/// Rule id of the string path separator rule.
pub const PATH002: &str = "PATH002";
/// Rule id of the path in command line rule.
pub const PATH003: &str = "PATH003";

/// One PATH verdict before the product interns its span.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathFinding {
    /// The rule id (`PATH001`).
    pub rule: &'static str,
    /// The severity; `Unresolved` when `reason` is set.
    pub severity: Severity,
    /// Repo-relative file the finding points into.
    pub file: String,
    /// Byte range in that file.
    pub range: (usize, usize),
    /// The message.
    pub message: String,
    /// Why an Unresolved finding could not decide; `None` for a resolved finding.
    pub reason: Option<UnresolvedReason>,
    /// The anchor the fingerprint is computed from.
    pub anchor: String,
}

impl PathFinding {
    /// Intern the span and build the pipeline [`Finding`]; `None` when the rule id is invalid.
    pub fn into_finding(self, files: &mut FileInterner) -> Option<Finding> {
        let parsed = self.rule.parse::<RuleId>();
        if let Err(err) = &parsed {
            tracing::error!(rule = self.rule, %err, "path finding names an invalid rule id");
        }
        let id = parsed.ok()?;
        let lo = TextSize::new(u32::try_from(self.range.0).unwrap_or(u32::MAX));
        let hi = TextSize::new(u32::try_from(self.range.1).unwrap_or(u32::MAX)).max(lo);
        let file = files.intern(&self.file);
        let span = Span::new(file, TextRange::new(lo, hi));
        let built = Finding::new(id, self.severity, Some(span), self.message, &self.anchor);
        Some(self.reason.map_or(built.clone(), |r| built.with_reason(r)))
    }
}

/// One file the PATH pass reads.
pub struct PathFile<'a> {
    /// Repo-relative path.
    pub path: &'a str,
    /// The language the walk detected for it.
    pub language: Language,
    /// The file text.
    pub text: &'a str,
}

/// What the PATH pass found and examined.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct PathReport {
    /// Findings of the three rules, sorted by file, rule and anchor.
    pub findings: Vec<PathFinding>,
    /// Files examined per rule (those whose language the rule can judge); absent when none.
    pub subjects: BTreeMap<&'static str, usize>,
    /// Rules whose whole scope is absent here (rule id to the reason), so zero subjects is not a gap.
    pub not_applicable: BTreeMap<&'static str, String>,
}

impl PathReport {
    /// Record `examined` files judged for `rule`: the subject count, or `why` it does not apply when none.
    // frob:ticket 01MBB3Q0MAEM6EM9QT4MXDN8DA
    pub(crate) fn tally(&mut self, rule: &'static str, examined: usize, why: &str) {
        if examined == 0 {
            self.not_applicable.insert(rule, why.to_owned());
        } else {
            self.subjects.insert(rule, examined);
        }
    }
}

/// `f`'s byte range for `range`, and the trimmed text of the line it starts on (`lines` are the file's lines).
// frob:ticket 01MBB3Q0MAEM6EM9QT4MXDN8DA
pub(crate) fn locate<'a>(
    f: &PathFile<'_>,
    lines: &[&'a str],
    range: TextRange,
) -> ((usize, usize), &'a str) {
    let at = (
        u32::from(range.start()) as usize,
        u32::from(range.end()) as usize,
    );
    let line = f.text[..at.0].bytes().filter(|b| *b == b'\n').count();
    (at, lines.get(line).copied().unwrap_or("").trim())
}

/// The severity and reason of a site: an Error when `certain`, else Unresolved for fidelity (never a guess).
// frob:ticket 01MBB3Q0MAEM6EM9QT4MXDN8DA
pub(crate) fn verdict(certain: bool) -> (Severity, Option<UnresolvedReason>) {
    if certain {
        (Severity::Error, None)
    } else {
        (Severity::Unresolved, Some(UnresolvedReason::Fidelity))
    }
}

/// Sort `findings` by file, range and anchor, so a report is deterministic.
// frob:ticket 01MBB3Q0MAEM6EM9QT4MXDN8DA
pub(crate) fn sort_by_range(findings: &mut [PathFinding]) {
    findings.sort_by(|a, b| (&a.file, a.range, &a.anchor).cmp(&(&b.file, b.range, &b.anchor)));
}

/// The message of a kind.
fn describe(kind: Kind) -> &'static str {
    match kind {
        Kind::AbsoluteHostPath => "absolute host path literal; build the path from a root instead",
        Kind::StringPathSeparator => {
            "path turned into a string and handled with a literal separator; use Path operations"
        }
        Kind::PathInCommandLine => {
            "path interpolated into one command-line string; pass it as its own argument"
        }
    }
}

/// Run `PATH001` to `PATH003` over `files` with `options`.
pub fn analyze(files: &[PathFile<'_>], options: &Options) -> PathReport {
    let mut report = PathReport::default();
    let mut examined = [0usize; 3];
    let mut undecided: BTreeSet<(Kind, &'static str)> = BTreeSet::new();
    let mut undecided_unsupported: BTreeSet<(&str, &str)> = BTreeSet::new();
    // The parse-and-scan of each file is independent and is the whole cost of the pass, so it
    // runs on the rayon pool; the fold below stays sequential so the report is deterministic.
    let scans: Vec<Result<path::Report, path::ScanError>> = files
        .par_iter()
        .map(|f| path::scan(f.language, f.text, options))
        .collect();
    for (f, scanned) in files.iter().zip(scans) {
        let scanned = match scanned {
            Ok(r) => r,
            Err(err) => {
                for rule in [PATH001, PATH002, PATH003] {
                    report.findings.push(unparsable_file(rule, f.path, &err));
                }
                continue;
            }
        };
        let lines: Vec<&str> = if scanned.sites.is_empty() {
            Vec::new()
        } else {
            f.text.lines().collect()
        };
        if !scanned_any(f.language) && crate::lang::is_code(f.language) {
            for rule in [PATH001, PATH002, PATH003] {
                if undecided_unsupported.insert((rule, f.language.name())) {
                    report
                        .findings
                        .push(unsupported_language(rule, f.path, f.language));
                }
            }
        }
        if scanned_any(f.language) {
            examined[0] += 1;
            if path::has_conversion_roles(f.language) {
                examined[1] += 1;
                examined[2] += 1;
            }
        }
        for site in &scanned.sites {
            let (start, end) = (
                u32::from(site.range.start()) as usize,
                u32::from(site.range.end()) as usize,
            );
            let line_text = lines
                .get(site.line.saturating_sub(1))
                .copied()
                .unwrap_or("");
            report.findings.push(PathFinding {
                rule: site.kind.rule_id(),
                severity: Severity::Error,
                file: f.path.to_owned(),
                range: (start, end),
                message: describe(site.kind).to_owned(),
                reason: None,
                anchor: format!("{}:{}", f.path, line_text.trim()),
            });
        }
        for kind in &scanned.unresolved {
            // One Unresolved verdict per rule and language, at the first file, not one per file.
            if !undecided.insert((*kind, f.language.name())) {
                continue;
            }
            report.findings.push(PathFinding {
                rule: kind.rule_id(),
                severity: Severity::Unresolved,
                file: f.path.to_owned(),
                range: (0, 0),
                message: format!(
                    "{} has no path-conversion roles, so {} cannot be decided",
                    f.path,
                    kind.rule_id()
                ),
                reason: Some(UnresolvedReason::Fidelity),
                anchor: format!("{}:unresolved:{}", f.path, kind.rule_id()),
            });
        }
    }
    for (id, n) in [PATH001, PATH002, PATH003].into_iter().zip(examined) {
        if n == 0 {
            report.not_applicable.insert(
                id,
                "no Rust, Python, TypeScript, JavaScript or C# files in the walk".to_owned(),
            );
        } else {
            report.subjects.insert(id, n);
        }
    }
    report
        .findings
        .sort_by(|a, b| (&a.file, a.rule, &a.anchor).cmp(&(&b.file, b.rule, &b.anchor)));
    tracing::info!(
        findings = report.findings.len(),
        subjects = ?report.subjects,
        "path pass done"
    );
    report
}

/// The Unresolved finding for a rule that has no detector for the code language of `path`.
///
/// Callers emit it once per rule and language, at the first file, so a language a pass cannot
/// judge is reported instead of silently skipped.
pub fn unsupported_language(rule: &'static str, path: &str, language: Language) -> PathFinding {
    tracing::debug!(
        rule,
        path,
        language = language.name(),
        "no detector: unresolved"
    );
    PathFinding {
        rule,
        severity: Severity::Unresolved,
        file: path.to_owned(),
        range: (0, 0),
        message: format!(
            "{rule} has no {} detector, so {path} cannot be judged",
            language.name()
        ),
        reason: Some(UnresolvedReason::Fidelity),
        anchor: format!("{path}:unresolved:{rule}"),
    }
}

/// The Unresolved finding for a file a rule's scanner could not parse.
///
/// A file that does not parse gets no verdict from the rule, so it must be reported rather than
/// silently counted as clean.
pub fn unparsable_file(rule: &'static str, path: &str, why: &dyn std::fmt::Display) -> PathFinding {
    tracing::warn!(rule, path, %why, "scan failed: unresolved");
    PathFinding {
        rule,
        severity: Severity::Unresolved,
        file: path.to_owned(),
        range: (0, 0),
        message: format!("{rule} cannot judge {path}: it could not be scanned ({why})"),
        reason: Some(UnresolvedReason::Fidelity),
        anchor: format!("{path}:unscannable:{rule}"),
    }
}

/// True when `language` has string literals the scanner reads.
fn scanned_any(language: Language) -> bool {
    matches!(
        language,
        Language::Rust | Language::Python | Language::CSharp
    ) || crate::lang::script_family(language)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A Java file gets one Unresolved finding per PATH rule, once per language.
    // frob:tests crates/grimble-lints/src/pass.rs::unsupported_language
    #[test]
    fn java_files_are_unresolved_once() {
        let files = [
            PathFile {
                path: "A.java",
                language: Language::Java,
                text: "class A {}\n",
            },
            PathFile {
                path: "B.java",
                language: Language::Java,
                text: "class B {}\n",
            },
        ];
        let r = analyze(&files, &Options::default());
        let n = r
            .findings
            .iter()
            .filter(|f| f.severity == Severity::Unresolved && f.file == "A.java")
            .count();
        assert_eq!(n, 3, "{:?}", r.findings);
        assert_eq!(r.findings.len(), 3);
    }

    /// A TSX file with an absolute host path literal is judged.
    // frob:tests crates/grimble-lints/src/pass.rs::scanned_any
    #[test]
    fn tsx_host_path_is_flagged() {
        let files = [PathFile {
            path: "a.tsx",
            language: Language::Tsx,
            text: "const a = '/home/u/a';\n",
        }];
        let r = analyze(&files, &Options::default());
        assert!(
            r.findings.iter().any(|f| f.rule == PATH001),
            "{:?}",
            r.findings
        );
    }
}
