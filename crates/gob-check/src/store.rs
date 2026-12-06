//! Cache payloads: findings as JSON free of interner ids (paths instead).

use gob_rules::{
    Applicability, Finding, Fix, FixKind, RequiredReason, RuleId, Severity, TextEdit,
    UnresolvedReason,
};
use gob_text::{FileId, FileInterner, Span, TextRange, TextSize};
use serde::{Deserialize, Serialize};

/// One edit of a stored fix.
#[derive(Serialize, Deserialize)]
struct StoredEdit {
    path: String,
    start: u32,
    end: u32,
    replacement: String,
}

/// A stored fix.
#[derive(Serialize, Deserialize)]
struct StoredFix {
    kind: FixKind,
    // frob:ticket 01M3ZX7E968R74N08V8DW4RJVG
    applicability: Applicability,
    title: String,
    edits: Vec<StoredEdit>,
}

/// A stored finding; the fingerprint is not kept (the pipeline recomputes it).
#[derive(Serialize, Deserialize)]
struct StoredFinding {
    rule: String,
    severity: Severity,
    span: Option<(String, u32, u32)>,
    message: String,
    fix: Option<StoredFix>,
    /// Why an Unresolved finding could not decide; kept so a warm run reports what a cold one did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reason: Option<UnresolvedReason>,
    /// The gate mark of a required Unresolved; kept for the same reason.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    required: Option<RequiredReason>,
}

fn range(start: u32, end: u32) -> TextRange {
    TextRange::new(TextSize::new(start), TextSize::new(end))
}

// frob:ticket 01M963DG5MAM4E70SW8Z052VCA
/// Serialize `findings` for the cache; spans whose file the interner does not know are dropped.
pub(crate) fn encode(findings: &[Finding], files: &FileInterner) -> Vec<u8> {
    let stored: Vec<StoredFinding> = findings
        .iter()
        .map(|f| StoredFinding {
            rule: f.rule.to_string(),
            severity: f.severity,
            span: f.span.and_then(|s| {
                files.path(s.file).map(|p| {
                    (
                        p.to_owned(),
                        u32::from(s.range.start()),
                        u32::from(s.range.end()),
                    )
                })
            }),
            message: f.message.clone(),
            fix: f.fix.as_ref().map(|fix| StoredFix {
                kind: fix.kind,
                // frob:ticket 01M3ZX7E968R74N08V8DW4RJVG
                applicability: fix.applicability,
                title: fix.title.clone(),
                edits: fix
                    .edits
                    .iter()
                    .filter_map(|e| {
                        files.path(e.file).map(|p| StoredEdit {
                            path: p.to_owned(),
                            start: u32::from(e.range.start()),
                            end: u32::from(e.range.end()),
                            replacement: e.replacement.clone(),
                        })
                    })
                    .collect(),
            }),
            reason: f.reason.clone(),
            required: f.required.clone(),
        })
        .collect();
    serde_json::to_vec(&stored).unwrap_or_else(|e| unreachable!("stored findings serialize: {e}"))
}

// frob:ticket 01M963DG5MAM4E70SW8Z052VCA
/// Rebuild findings from a cache payload; `None` when it is undecodable or names an unknown file.
pub(crate) fn decode(
    bytes: &[u8],
    mut file_id: impl FnMut(&str) -> Option<FileId>,
) -> Option<Vec<Finding>> {
    let stored: Vec<StoredFinding> = match serde_json::from_slice(bytes) {
        Ok(s) => s,
        Err(err) => {
            tracing::warn!(%err, "cached findings undecodable");
            return None;
        }
    };
    let mut out = Vec::with_capacity(stored.len());
    for s in stored {
        let rule: RuleId = s.rule.parse().ok()?;
        let span = match &s.span {
            Some((path, a, b)) => Some(Span::new(file_id(path)?, range(*a, *b))),
            None => None,
        };
        let anchor = s
            .span
            .as_ref()
            .map_or("", |(p, _, _)| p.as_str())
            .to_owned();
        let mut finding = Finding::new(rule, s.severity, span, s.message, &anchor);
        if let Some(fix) = s.fix {
            let mut edits = Vec::with_capacity(fix.edits.len());
            for e in fix.edits {
                edits.push(TextEdit {
                    file: file_id(&e.path)?,
                    range: range(e.start, e.end),
                    replacement: e.replacement,
                });
            }
            finding = finding.with_fix(Fix {
                kind: fix.kind,
                // frob:ticket 01M3ZX7E968R74N08V8DW4RJVG
                applicability: fix.applicability,
                title: fix.title,
                edits,
            });
        }
        if let Some(reason) = s.reason {
            finding = finding.with_reason(reason);
        }
        if let Some(required) = s.required {
            finding = finding.with_required(required);
        }
        out.push(finding);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/gob-check/src/store.rs::decode
    // frob:ticket 01M963DG5MAM4E70SW8Z052VCA
    #[test]
    fn a_cached_finding_keeps_its_reason_and_required_mark() {
        let files = FileInterner::default();
        let f = Finding::new(
            "SYS013".parse().unwrap(),
            Severity::Unresolved,
            None,
            "m".to_owned(),
            "a",
        )
        .with_reason(UnresolvedReason::EdgeUnknown)
        .with_required(RequiredReason::EvaluationFailed {
            rule: "SYS013".to_owned(),
            error: "e".to_owned(),
        });
        let back = decode(&encode(std::slice::from_ref(&f), &files), |_| None).unwrap();
        assert_eq!(back[0].reason, f.reason);
        assert_eq!(back[0].required, f.required);
    }
}
