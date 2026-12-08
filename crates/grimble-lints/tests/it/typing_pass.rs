//! Acceptance of the TYPING004 pass: unvalidated boundary casts fire, validated parses are clean.
// frob:ticket 01M4D95Q9WWPDZH86CMBMAZEDQ

use gob_languages::Language;
use grimble_lints::pass::PathFile;
use grimble_lints::typing_pass::{TYPING004, analyze};

fn run(
    path: &'static str,
    language: Language,
    text: &'static str,
) -> grimble_lints::pass::PathReport {
    analyze(&[PathFile {
        path,
        language,
        text,
    }])
}

// frob:tests crates/grimble-lints/src/typing_pass.rs::analyze
#[test]
fn awaited_json_cast_fires() {
    let r = run(
        "src/api.ts",
        Language::TypeScript,
        "async function f(res: Response) {\n  return (await res.json()) as User;\n}\n",
    );
    assert_eq!(r.findings.len(), 1);
    assert_eq!(r.findings[0].rule, TYPING004);
    assert_eq!(r.subjects.get(TYPING004), Some(&1));
}

// frob:tests crates/grimble-lints/src/typing_pass.rs::analyze
#[test]
fn schema_parse_is_clean() {
    let r = run(
        "src/api.ts",
        Language::TypeScript,
        "async function f(res: Response) {\n  return schema.parse(await res.json());\n}\n",
    );
    assert!(r.findings.is_empty());
}

// frob:ticket 01M9A6CK3TEY0A280EDEVE1EES
// frob:tests crates/grimble-lints/src/typing_pass.rs::analyze
#[test]
fn no_typescript_is_not_applicable() {
    let r = run("a.md", Language::Markdown, "# x\n");
    assert!(r.findings.is_empty());
    assert!(r.not_applicable.contains_key(TYPING004));
}

// frob:ticket 01M9A6CK3TEY0A280EDEVE1EES
// frob:tests crates/grimble-lints/src/typing_pass.rs::analyze
#[test]
fn a_project_language_the_scan_does_not_read_is_unresolved_once() {
    let file = |path, text| PathFile {
        path,
        language: Language::Python,
        text,
    };
    let r = analyze(&[file("a.py", "x = 1\n"), file("b.py", "y = 2\n")]);
    assert_eq!(r.findings.len(), 1, "{:?}", r.findings);
    assert_eq!(r.findings[0].severity, gob_rules::Severity::Unresolved);
    assert_eq!(r.findings[0].file, "a.py");
}
