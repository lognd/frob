//! `frob refactor move/rename --apply` needs a live lease that covers the paths it writes (`E-REFACTOR-NOT-LEASED`),
//! and the `refactor` tutorial topic is reachable from `--help`, `explain` and the next breadcrumbs.
// frob:ticket 01MAKA8ZH3PHQ28AT7H05E6Z64
// frob:ticket 01MAKA901XDE92A9YNTK6BGH9A

use serde_json::Value;

use super::refactor_list::{fixture, frob_raw};

fn tree_has(dir: &std::path::Path, rel: &str) -> bool {
    dir.join(rel).exists()
}

// frob:tests crates/frob/src/refactor_lease.rs::require_lease
#[test]
fn apply_without_a_lease_is_refused_and_writes_nothing() {
    let dir = fixture();
    let r = dir.path();
    for args in [
        &[
            "refactor",
            "move",
            "src/util.rs",
            "src/helpers.rs",
            "--apply",
        ][..],
        &[
            "refactor",
            "rename",
            "src/util.rs::helper",
            "assist",
            "--apply",
        ][..],
    ] {
        let (code, text) = frob_raw(r, args);
        assert_eq!(code, 3, "{args:?}: {text}");
        assert!(text.contains("E-REFACTOR-NOT-LEASED"), "{text}");
        assert!(text.contains("frob work"), "{text}");
    }
    assert!(tree_has(r, "src/util.rs") && !tree_has(r, "src/helpers.rs"));
    let (code, text) = frob_raw(r, &["refactor", "move", "src/util.rs", "src/helpers.rs"]);
    assert_eq!(code, 0, "the plan needs no lease: {text}");
}

// frob:tests crates/frob/src/refactor_lease.rs::require_lease
#[test]
fn a_lease_that_does_not_cover_the_path_is_refused_naming_lease_widen() {
    let dir = fixture();
    let r = dir.path();
    let made = frob_raw(
        r,
        &[
            "--json",
            "ticket",
            "new",
            "--title",
            "docs",
            "--scope",
            "src/**",
            "--points",
            "1",
            "--acceptance",
            "done",
            "--standalone",
            "--reason",
            "fixture",
        ],
    )
    .1;
    let id = serde_json::from_str::<Value>(&made).expect("json")["data"]["id"]
        .as_str()
        .expect("id")
        .to_owned();
    assert_eq!(frob_raw(r, &["work", "--here", &id]).0, 0);
    let (code, text) = frob_raw(
        r,
        &[
            "refactor",
            "move",
            "docs/guide.md",
            "docs/manual.md",
            "--apply",
        ],
    );
    assert_eq!(code, 3, "{text}");
    assert!(
        text.contains("E-REFACTOR-NOT-LEASED") && text.contains("lease widen"),
        "{text}"
    );
    assert!(tree_has(r, "docs/guide.md") && !tree_has(r, "docs/manual.md"));
    let (code, text) = frob_raw(
        r,
        &[
            "refactor",
            "move",
            "src/util.rs",
            "src/helpers.rs",
            "--apply",
        ],
    );
    assert_eq!(code, 0, "a path inside the lease applies: {text}");
}

// frob:tests crates/frob/src/refactor_errors.rs::NOT_LEASED
#[test]
fn explain_has_a_page_for_the_lease_refusal_and_links_the_topic() {
    let dir = fixture();
    let (code, text) = frob_raw(dir.path(), &["explain", "E-REFACTOR-NOT-LEASED"]);
    assert_eq!(code, 0, "{text}");
    assert!(text.contains("frob work"), "{text}");
    assert!(text.contains("tutorial refactor"), "{text}");
}

// frob:tests crates/frob/src/tutorial_cmd.rs::TOPICS
#[test]
fn the_refactor_topic_exists_and_every_refactor_verb_and_error_points_at_it() {
    let dir = fixture();
    let r = dir.path();
    let (code, text) = frob_raw(r, &["tutorial", "refactor", "--text"]);
    assert_eq!(code, 0, "{text}");
    for word in [
        "refactor list",
        "refactor move",
        "refactor rename",
        "--cochange",
    ] {
        assert!(text.contains(word), "{word}: {text}");
    }
    assert!(frob_raw(r, &["tutorial", "--text"]).1.contains("refactor"));
    for verb in ["list", "move", "rename"] {
        let (code, help) = frob_raw(r, &["refactor", verb, "--help"]);
        assert_eq!(code, 0, "{verb}: {help}");
        assert!(help.contains("tutorial refactor"), "{verb}: {help}");
    }
    for code in [
        "E-REFACTOR-TARGET",
        "E-MOVE-EXISTS",
        "E-RENAME-NAME",
        "E-REKEY-DIGEST",
    ] {
        let (status, text) = frob_raw(r, &["explain", code]);
        assert_eq!(status, 0, "{code}: {text}");
        assert!(text.contains("tutorial refactor"), "{code}: {text}");
    }
}
