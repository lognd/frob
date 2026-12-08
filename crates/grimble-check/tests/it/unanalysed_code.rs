#![allow(
    clippy::disallowed_methods,
    reason = "a test writes fixtures and reads the run it just made, not a walked snapshot"
)]
//! Conformance: a rule that judges some project language reports every other one Unresolved.
//!
//! A rule that silently reports clean over code it cannot read is the worst kind of false pass.
//! One tiny repo per project language (the list is `grimble_lints::lang::is_project_language`,
//! not a hand-copied one) is checked; a rule that examined subjects in one language but none in
//! another must carry an Unresolved finding for the language it skipped, or sit in [`ALLOWED`]
//! with a ticket and a reason. The list may only shrink: an entry that no longer fails is an error.

// frob:ticket 01M9A601VTKV35W11EAN66SKR6

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use gob_languages::Language;
use grimble_check::{CheckOptions, run, sibling_document};
use grimble_lints::lang::is_project_language;

/// A rule known to skip a language without saying so: `(rule, language, ticket, reason)`.
const ALLOWED: &[(&str, &str, &str, &str)] = &[];

const TS_SRC: &str = "export function f(x: number): number {\n  return g(x);\n}\nfunction g(x: number): number {\n  return x + 1;\n}\n";
const JS_SRC: &str =
    "export function f(x) {\n  return g(x);\n}\nfunction g(x) {\n  return x + 1;\n}\n";
const JS_TEST: &str =
    "import { f } from './a';\n\ntest('f', () => {\n  expect(f(1)).toBe(2);\n});\n";
const RS_SRC: &str = "pub fn f(x: u32) -> u32 {\n    g(x)\n}\n\nfn g(x: u32) -> u32 {\n    x + 1\n}\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn f_adds_one() {\n        assert_eq!(super::f(1), 2);\n    }\n}\n";
const PY_SRC: &str = "def f(x):\n    return _g(x)\n\n\ndef _g(x):\n    return x + 1\n";
const PY_TEST: &str = "from a import f\n\n\ndef test_f():\n    assert f(1) == 2\n";
const CS_SRC: &str = "class A {\n    public int F(int x) {\n        return G(x);\n    }\n\n    private int G(int x) {\n        return x + 1;\n    }\n}\n";
const CS_TEST: &str = "class ATests {\n    [Fact]\n    public void F() {\n        Assert.Equal(2, new A().F(1));\n    }\n}\n";

/// What one single-language repo produced, per rule.
#[derive(Default)]
struct Scan {
    /// Subjects each rule examined.
    subjects: BTreeMap<String, usize>,
    /// The rules that reported at least one Unresolved finding naming this language.
    unresolved: BTreeSet<String>,
}

/// The fixture files for one project language: a source file with a private helper, and a test.
// frob:ticket 01M9A601VTKV35W11EAN66SKR6
fn fixture(language: Language) -> Vec<(&'static str, &'static str)> {
    match language {
        Language::Rust => vec![("src/a.rs", RS_SRC)],
        Language::Python => vec![("src/a.py", PY_SRC), ("tests/test_a.py", PY_TEST)],
        Language::CSharp => vec![("src/A.cs", CS_SRC), ("tests/ATests.cs", CS_TEST)],
        Language::TypeScript => vec![("src/a.ts", TS_SRC), ("src/a.test.ts", JS_TEST)],
        Language::Tsx => vec![("src/a.tsx", TS_SRC), ("src/a.test.tsx", JS_TEST)],
        Language::JavaScript => vec![("src/a.js", JS_SRC), ("src/a.test.js", JS_TEST)],
        Language::Jsx => vec![("src/a.jsx", JS_SRC), ("src/a.test.jsx", JS_TEST)],
        other => panic!(
            "{} is a project language with no conformance fixture; add one",
            other.name()
        ),
    }
}

/// The project languages, from the one shared list.
// frob:ticket 01M9A601VTKV35W11EAN66SKR6
fn project_languages() -> Vec<Language> {
    Language::ALL
        .into_iter()
        .filter(|l| is_project_language(*l))
        .collect()
}

/// Write `files` under a fresh repo root.
// frob:ticket 01M9A601VTKV35W11EAN66SKR6
fn write_repo(dir: &Path, files: &[(&str, &str)]) {
    std::fs::write(dir.join("grimble.toml"), "[check]\n").unwrap();
    for (rel, text) in files {
        let path = dir.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
}

/// Check a repo holding only `language`'s fixture and fold the result into a [`Scan`].
// frob:ticket 01M9A601VTKV35W11EAN66SKR6
fn scan(language: Language) -> Scan {
    let files = fixture(language);
    let dir = tempfile::tempdir().unwrap();
    write_repo(dir.path(), &files);
    let r = run(dir.path(), &CheckOptions::default()).unwrap();
    let doc = sibling_document(&r);
    let unresolved = doc["findings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|f| f["severity"] == "unresolved")
        .filter(|f| {
            let at = f["file"].as_str().unwrap_or_default();
            let said = f["message"].as_str().unwrap_or_default();
            files.iter().any(|(rel, _)| at.ends_with(rel)) || said.contains(language.name())
        })
        .filter_map(|f| f["rule"].as_str().map(str::to_owned))
        .collect();
    Scan {
        subjects: r.report.subjects_examined.clone(),
        unresolved,
    }
}

/// Every `(rule, language)` where the rule judges another language but says nothing here.
// frob:ticket 01M9A601VTKV35W11EAN66SKR6
fn silent_gaps(scans: &BTreeMap<&'static str, Scan>) -> BTreeSet<(String, String)> {
    let judging: BTreeSet<&String> = scans
        .values()
        .flat_map(|s| s.subjects.iter().filter(|(_, n)| **n > 0).map(|(r, _)| r))
        .collect();
    let mut gaps = BTreeSet::new();
    for (language, scan) in scans {
        for rule in &judging {
            let judged = scan.subjects.get(*rule).is_some_and(|n| *n > 0);
            if !judged && !scan.unresolved.contains(*rule) {
                gaps.insert(((*rule).clone(), (*language).to_owned()));
            }
        }
    }
    gaps
}

// frob:ticket 01M9A601VTKV35W11EAN66SKR6
// frob:tests crates/grimble-check/src/product.rs::Grimble
#[test]
fn no_rule_is_silently_clean_over_a_project_language_it_does_not_judge() {
    let scans: BTreeMap<&'static str, Scan> = project_languages()
        .into_iter()
        .map(|l| (l.name(), scan(l)))
        .collect();
    let allowed: BTreeSet<(String, String)> = ALLOWED
        .iter()
        .map(|(r, l, _, _)| ((*r).to_owned(), (*l).to_owned()))
        .collect();
    let gaps = silent_gaps(&scans);
    let new: Vec<_> = gaps.difference(&allowed).collect();
    let stale: Vec<_> = allowed.difference(&gaps).collect();
    assert!(
        new.is_empty(),
        "rules skip a project language without an Unresolved finding (fix the rule or add a ticketed ALLOWED entry): {new:?}"
    );
    assert!(
        stale.is_empty(),
        "ALLOWED entries that no longer fail must be removed: {stale:?}"
    );
}

// frob:ticket 01M9A601VTKV35W11EAN66SKR6
// frob:tests crates/grimble-check/src/product.rs::Grimble
#[test]
fn every_allowlist_entry_names_a_ticket_and_a_reason() {
    for (rule, language, ticket, reason) in ALLOWED {
        assert_eq!(ticket.len(), 26, "{rule}/{language} needs a ticket id");
        assert!(reason.len() > 10, "{rule}/{language} needs a reason");
    }
}
