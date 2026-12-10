//! A ticket-scoped run reports a missing coverage report only for a language the ticket touches.

use std::collections::BTreeSet;

use gob_rules::Finding;

/// The extensions of each language `COV004` measures; the name is the first word of its message.
const LANGUAGES: [(&str, &[&str]); 4] = [
    ("rust", &["rs"]),
    ("python", &["py", "pyi"]),
    ("csharp", &["cs"]),
    (
        "javascript",
        &["js", "mjs", "cjs", "jsx", "ts", "mts", "cts", "tsx"],
    ),
];

// frob:ticket 01M9G9VR4M6G6RDX10MY56A1FQ
/// The language a spanless `COV004` finding names, when it is a missing-report finding.
fn language_of(f: &Finding) -> Option<&'static str> {
    if f.rule.as_str() != "COV004" || f.span.is_some() {
        return None;
    }
    let word = f.message.split_whitespace().next()?;
    LANGUAGES.iter().map(|(n, _)| *n).find(|n| *n == word)
}

// frob:ticket 01M9G9VR4M6G6RDX10MY56A1FQ
/// True when some path of `cone` has an extension of `language`.
fn touches(cone: &BTreeSet<String>, language: &str) -> bool {
    let exts = LANGUAGES
        .iter()
        .find(|(n, _)| *n == language)
        .map_or(&[][..], |(_, e)| *e);
    cone.iter()
        .any(|p| p.rsplit_once('.').is_some_and(|(_, e)| exts.contains(&e)))
}

// frob:ticket 01M9G9VR4M6G6RDX10MY56A1FQ
/// Drop each spanless `COV004` missing-report finding for a language no file of the ticket's `cone` is written in.
///
/// `frob check --ticket` and `frob land` share this, so a Rust-only ticket is not judged by the
/// repository's missing JavaScript report; the unscoped check still reports it.
pub(crate) fn retain_touched(findings: &mut Vec<Finding>, cone: &BTreeSet<String>) {
    findings.retain(|f| language_of(f).is_none_or(|l| touches(cone, l)));
}

#[cfg(test)]
mod tests {
    use super::*;
    use gob_rules::Severity;

    fn cov(message: &str) -> Finding {
        Finding::new(
            "COV004".parse().expect("a rule id"),
            Severity::Error,
            None,
            message,
            "k",
        )
    }

    fn cone(paths: &[&str]) -> BTreeSet<String> {
        paths.iter().map(|p| (*p).to_owned()).collect()
    }

    // frob:ticket 01M9G9VR4M6G6RDX10MY56A1FQ
    // frob:tests crates/frob-check/src/cov_scope.rs::retain_touched
    #[test]
    fn a_rust_only_cone_drops_the_javascript_report_finding_and_keeps_rust() {
        let mut found = vec![
            cov("javascript has tests but no coverage report; run x"),
            cov("rust has tests but no coverage report; run x"),
        ];
        retain_touched(&mut found, &cone(&["crates/a/src/lib.rs"]));
        assert_eq!(found.len(), 1);
        assert!(found[0].message.starts_with("rust"));
    }

    // frob:ticket 01M9G9VR4M6G6RDX10MY56A1FQ
    // frob:tests crates/frob-check/src/cov_scope.rs::retain_touched
    #[test]
    fn a_cone_with_a_typescript_file_keeps_the_javascript_finding() {
        let mut found = vec![cov("javascript coverage not run: `node` is not installed")];
        retain_touched(&mut found, &cone(&["web/app.ts"]));
        assert_eq!(found.len(), 1);
    }
}
