//! DOC007: a document under `docs/` that no link chain from a root page reaches.

// frob:ticket 01M67VEKBESFK2C23JMXV82RW9

use crate::common;

use frob_obligations::InvariantsConfig;
use gob_rules::Finding;

/// Evaluate a tree holding `files`; return the DOC007 findings.
fn doc007(files: &[(&str, &str)]) -> Vec<Finding> {
    let dir = tempfile::tempdir().expect("tempdir");
    common::write_tree(dir.path(), &[("frob.toml", "")]);
    common::write_tree(dir.path(), files);
    let config = InvariantsConfig::load(dir.path()).expect("config");
    let eval = common::evaluate_tree(dir.path(), None, &config, None);
    eval.findings
        .into_iter()
        .filter(|f| f.rule.as_str() == "DOC007")
        .collect()
}

// frob:ticket 01M9P49CH0CGSB9RZYD1H47B6B
// frob:tests crates/frob-obligations/src/unity.rs::checked_paths
#[test]
fn check_exclude_paths_are_not_reported_by_doc003_or_doc007() {
    let tree = |toml: &str| {
        let dir = tempfile::tempdir().expect("tempdir");
        common::write_tree(
            dir.path(),
            &[
                ("frob.toml", toml),
                ("docs/README.md", "# Index\n\nStatus: current\n"),
                ("docs/spec/lost.md", "# Lost\n"),
            ],
        );
        let config = InvariantsConfig::load(dir.path()).expect("config");
        common::evaluate_tree(dir.path(), None, &config, None)
            .findings
            .into_iter()
            .filter(|f| matches!(f.rule.as_str(), "DOC003" | "DOC007"))
            .filter(|f| f.message.contains("no page links") || f.message.contains("Status"))
            .count()
    };
    assert!(tree("") >= 2, "the page is reported without the exclude");
    assert_eq!(tree("[check]\nexclude = [\"docs/spec/**\"]\n"), 0);
}

// frob:ticket 01M9P49ETMKNPDCXME9KHM5DDC
// frob:tests doc007
#[test]
fn page_nothing_links_to_is_named_with_the_heuristic() {
    let found = doc007(&[
        ("docs/README.md", "# Index\n\n[a](a.md)\n"),
        ("docs/a.md", "# A\n"),
        ("docs/lost.md", "# Lost\n"),
    ]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].message.contains("frob:defer DOC007") && !found[0].message.contains("frob:waive"),
        "{}",
        found[0].message
    );
}

// frob:tests doc007
#[test]
fn pages_reached_from_the_index_or_a_root_page_are_clean() {
    let found = doc007(&[
        ("README.md", "# Root\n\n[g](docs/guide/)\n"),
        ("docs/README.md", "# Index\n\n[a](a.md)\n"),
        ("docs/a.md", "# A\n"),
        ("docs/guide/README.md", "# Guide\n"),
    ]);
    assert!(found.is_empty(), "{found:?}");
}

// frob:ticket 01M9PY6S8AYPRXE3W5V9GJR6ST
// frob:tests doc007
#[test]
fn the_deferral_the_message_suggests_is_a_known_directive_and_silences_the_page() {
    let found = doc007(&[
        ("docs/README.md", "# Index\n"),
        (
            "docs/lost.md",
            "# Lost\n\n<!-- frob:defer DOC007 because=\"tool entry\" ticket=01M9PY6S8AYPRXE3W5V9GJR6ST -->\n",
        ),
    ]);
    assert!(
        found
            .iter()
            .all(|f| f.severity != gob_rules::Severity::Error),
        "{found:?}"
    );
}

// frob:tests doc007
#[test]
fn historical_pages_are_exempt() {
    let found = doc007(&[
        ("docs/README.md", "# Index\n"),
        ("docs/old.md", "# Old\n\nStatus: historical\n"),
    ]);
    assert!(found.is_empty(), "{found:?}");
}
