//! PROC002: no print macro in verb code outside the configured presenter crates.
//!
//! A repository-local policy (`[check] output_presenters`): human output goes
//! through logging, and only the listed presenter crates may write to
//! stdout/stderr directly. Macro invocations are found in the syntax tree
//! (`macro_invocation` nodes), never by a text search, so strings, comments
//! and look-alike identifiers cannot fire it. Test code (`#[cfg(test)]`,
//! `#[test]`), `src/bin/`, `build.rs` and integration tests are not verb code.

// frob:ticket 01M5XMN90BZAYHQSK214270F1C
// frob:ticket 01M9XB26ZD7AJTW37QC77RRRS8
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use tracing::debug;

/// Macros that write straight to stdout or stderr.
const PRINT_MACROS: [&str; 4] = ["println", "eprintln", "print", "eprint"];

/// One forbidden macro invocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proc002Hit {
    /// File containing the invocation.
    pub path: PathBuf,
    /// 1-based line.
    pub line: usize,
    /// 1-based column of the invocation.
    pub col: usize,
    /// Byte offset of the invocation start.
    pub start: usize,
    /// Byte offset one past the end of the invocation.
    pub end: usize,
    /// The macro name, without the `!`.
    pub name: String,
}

/// Whether `rel` (repo-relative, forward slashes) is verb code the rule checks.
///
/// That is `crates/<crate>/src/**/*.rs` of a crate not in `presenters`, minus
/// `src/main.rs` and `src/bin/`. An empty `presenters` means no policy.
pub fn is_checked_path(rel: &str, presenters: &[String]) -> bool {
    if presenters.is_empty() {
        return false;
    }
    let parts: Vec<&str> = rel.split('/').collect();
    let ["crates", krate, "src", rest @ ..] = parts.as_slice() else {
        return false;
    };
    let is_bin = rest.first() == Some(&"bin") || rest == ["main.rs"];
    let checked = Path::new(rel).extension().is_some_and(|x| x == "rs")
        && !is_bin
        && !presenters.iter().any(|p| p == krate);
    debug!(rel, checked, "out-of-presenter path classified");
    checked
}

/// Scan one file's text; only print-macro invocations in non-test code match.
///
/// Test items come from the adapter's test spans. A file that does not parse yields no hits (as
/// before); in a parsed file no item is exempt unless a test span covers it.
pub fn scan_text(path: &Path, text: &str) -> Vec<Proc002Hit> {
    let Some((tests, calls)) = gob_symbols::rust_test_spans_and_macros(text) else {
        debug!(path = ?path, "proc002 skipped: file did not parse");
        return Vec::new();
    };
    let mut aliased = BTreeMap::new();
    for u in gob_symbols::path_uses("rust", text) {
        let name = u.path.strip_prefix("std::").unwrap_or("");
        if u.call && PRINT_MACROS.contains(&name) {
            aliased.insert(u.offset, name.to_owned());
        }
    }
    let mut hits = Vec::new();
    for call in calls {
        if tests.iter().any(|t| t.contains(&call.span.start)) {
            continue;
        }
        // A macro the import system resolves to a std print macro is flagged under any spelling
        // (`use std::println as say; say!(..)`); one it cannot place keeps its written name, so
        // an unresolved name is never silently dropped.
        let name = aliased
            .get(&call.name_offset)
            .map(String::as_str)
            .or_else(|| call.written.rsplit("::").next())
            .unwrap_or("");
        if PRINT_MACROS.contains(&name) {
            hits.push(Proc002Hit {
                path: path.to_path_buf(),
                line: call.line,
                col: call.col,
                start: call.span.start,
                end: call.span.end,
                name: name.to_owned(),
            });
        }
    }
    hits
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/gob-check/src/proc002.rs::scan_text
    #[test]
    fn flags_macro_invocations_not_text() {
        let src = "// println!(\"a\")\nfn f() {\n    let s = \"println!\";\n    println!(\"x\");\n    std::eprintln!(\"y\");\n    my_println(1);\n    format!(\"z\");\n}\n";
        let hits = scan_text(Path::new("x.rs"), src);
        let seen: Vec<_> = hits.iter().map(|h| (h.line, h.name.as_str())).collect();
        assert_eq!(seen, vec![(4, "println"), (5, "eprintln")]);
        assert_eq!(hits[0].col, 5);
    }

    // frob:ticket 01M9XB26ZD7AJTW37QC77RRRS8
    // frob:tests crates/gob-check/src/proc002.rs::scan_text
    #[test]
    fn an_aliased_print_macro_is_still_flagged_and_an_unknown_one_is_not_dropped() {
        let src = "use std::println as say;\nfn f() {\n    say!(\"x\");\n    mystery!(\"y\");\n    eprintln!(\"z\");\n}\n";
        let hits = scan_text(Path::new("x.rs"), src);
        let seen: Vec<_> = hits.iter().map(|h| (h.line, h.name.as_str())).collect();
        assert_eq!(seen, vec![(3, "println"), (5, "eprintln")]);
    }

    // frob:tests crates/gob-check/src/proc002.rs::scan_text
    #[test]
    fn test_code_is_exempt() {
        let src = "#[cfg(test)]\nmod tests {\n    fn t() { println!(\"a\"); }\n}\n#[test]\nfn u() { print!(\"b\"); }\nfn real() { eprint!(\"c\"); }\n";
        let hits = scan_text(Path::new("x.rs"), src);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].line, 7);
    }

    // frob:ticket 01M9XB2863HCWJNWZBCAJWVT6H
    // frob:tests crates/gob-check/src/proc002.rs::scan_text
    #[test]
    fn every_test_attribute_form_exempts_its_item() {
        for attr in [
            "#[test]",
            "#[tokio::test]",
            "#[tokio::test(flavor = \"x\")]",
            "#[rstest]",
            "#[cfg(test)]",
        ] {
            let src =
                format!("{attr}\nfn t() {{ println!(\"a\"); }}\nfn real() {{ eprint!(\"c\"); }}\n");
            let hits = scan_text(Path::new("x.rs"), &src);
            assert_eq!(hits.len(), 1, "{attr}");
        }
        let src = "#[test]\n#[ignore]\nfn t() { println!(\"a\"); }\n#[ignore]\nfn u() { println!(\"b\"); }\n";
        let hits = scan_text(Path::new("x.rs"), src);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].line, 5);
    }

    // frob:tests crates/gob-check/src/proc002.rs::is_checked_path
    #[test]
    fn only_non_presenter_crate_sources_are_checked() {
        let p = ["frob-present".to_owned()];
        assert!(is_checked_path("crates/other/src/lib.rs", &p));
        assert!(is_checked_path("crates/other/src/a/b.rs", &p));
        assert!(!is_checked_path("crates/frob-present/src/lib.rs", &p));
        assert!(!is_checked_path("crates/other/src/bin/tool.rs", &p));
        assert!(!is_checked_path("crates/other/src/main.rs", &p));
        assert!(!is_checked_path("crates/other/tests/it.rs", &p));
        assert!(!is_checked_path("crates/other/build.rs", &p));
        assert!(!is_checked_path("crates/other/src/lib.rs", &[]));
    }
}
