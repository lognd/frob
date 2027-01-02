//! `grimble explain` end to end: the embedded page equals the generated one, unknown ids exit 2.

// frob:ticket 01M3ZX7ZD77ZW385N5B992NX3A

use std::path::Path;

use gob_cli::run_for_test;

fn page_on_disk(id: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/reference/rules")
        .join(format!("{id}.md"));
    std::fs::read_to_string(path).expect("generated page")
}

// frob:tests crates/grimble/src/explain_cmd.rs::Explain
// frob:tests crates/gob-cli/src/explain_entry.rs::Cli.explain_rule
#[test]
fn explain_prints_the_embedded_page_matching_the_generated_one() {
    let cwd = std::env::temp_dir();
    let cli = grimble::cli();
    let (code, stdout, _) = run_for_test(&cli, &["explain", "CAP002", "--text"], &cwd);
    assert_eq!(code, 0, "{stdout}");
    let page = stdout
        .trim_end()
        .strip_suffix("next: grimble check")
        .expect("a rule page ends in its next step");
    assert_eq!(page.trim_end(), page_on_disk("CAP002").trim_end());
    let (code, json, _) = run_for_test(&cli, &["explain", "cap002", "--json"], &cwd);
    assert_eq!(code, 0, "{json}");
    let doc: serde_json::Value = serde_json::from_str(&json).expect("json");
    assert_eq!(doc["data"]["id"], "CAP002");
    assert_eq!(
        doc["data"]["page"].as_str().expect("page"),
        page_on_disk("CAP002")
    );
}

// frob:tests crates/grimble/src/explain_cmd.rs::Explain
// frob:tests crates/gob-cli/src/explain_entry.rs::Cli.unknown_id
#[test]
fn explain_of_an_unknown_id_suggests_the_closest_and_exits_2() {
    let cwd = std::env::temp_dir();
    let cli = grimble::cli();
    let (code, stdout, stderr) = run_for_test(&cli, &["explain", "CAP00", "--text"], &cwd);
    assert_eq!(code, 2, "{stdout}{stderr}");
    let all = format!("{stdout}{stderr}");
    assert!(
        all.contains("did you mean") && all.contains("CAP002"),
        "{all}"
    );
}

// frob:ticket 01MA59QQTQQE4TDBAMKQP3VV3M
// frob:tests crates/grimble/src/explain_cmd.rs::Explain
#[test]
fn explain_layers_and_flow_read_the_declared_flows() {
    let dir = tempfile::tempdir().expect("tmp");
    std::fs::create_dir_all(dir.path().join("design")).expect("mkdir");
    std::fs::write(
        dir.path().join("design/m.grmb"),
        "grimble = \"2\";\nmodule m;\nnode web { owns \"web/**\"; }\nnode api { owns \"api/**\"; surface \"api/r.py::*\"; }\nflow f_web_api : web calls api { sends Pii; returns Internal; }\n",
    )
    .expect("model");
    std::fs::write(
        dir.path().join("grimble.toml"),
        "[grimble]\nmodels = [\"design/m.grmb\"]\n",
    )
    .expect("config");
    let cli = grimble::cli();
    let (code, out, err) = run_for_test(&cli, &["explain", "layers", "--text"], dir.path());
    assert_eq!(code, 0, "{out}{err}");
    assert!(
        out.contains("rank 0: api") && out.contains("rank 1: web"),
        "{out}"
    );
    let (code, out, err) = run_for_test(
        &cli,
        &["explain", "flow", "f_web_api", "--text"],
        dir.path(),
    );
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("flow f_web_api: web calls api"), "{out}");
    // the binding's half: the crossing, the approval and the claims that read the flow
    // frob:ticket 01MBB9RKR7KR81HMRX2DM4895V
    assert!(out.contains("crossing:"), "{out}");
    assert!(out.contains("approval:"), "{out}");
    assert!(out.contains("claims: none reads this flow"), "{out}");
    let (code, out, err) = run_for_test(&cli, &["explain", "flow", "nope", "--text"], dir.path());
    assert_eq!(code, 2, "{out}{err}");
    let all = format!("{out}{err}");
    for label in ["here:", "wants:", "got:", "fix:", "see:"] {
        assert!(all.contains(label), "{label} missing: {all}");
    }
}

// frob:ticket 01MA5Z10HQF3R5F20KT32PMFZ7
// frob:tests crates/grimble/src/explain_cmd.rs::Explain.rule_or_entry
// frob:tests crates/gob-product/src/shared_pages.rs::SHARED_PAGES
#[test]
fn explain_resolves_the_shared_adopt_and_ladder_pages() {
    let cwd = std::env::temp_dir();
    let cli = grimble::cli();
    for id in ["ADOPT003", "LADDER001"] {
        let (code, json, _) = run_for_test(&cli, &["explain", id, "--json"], &cwd);
        assert_eq!(code, 0, "{id}: {json}");
        let doc: serde_json::Value = serde_json::from_str(&json).expect("json");
        assert_eq!(
            doc["data"]["page"].as_str(),
            Some(page_on_disk(id).as_str()),
            "{id}"
        );
    }
}

// frob:ticket 01MA5Z10HQF3R5F20KT32PMFZ7
// frob:tests crates/grimble/src/explain_cmd.rs::Explain.words
#[test]
fn explain_of_a_two_word_verb_prints_its_breadcrumbs() {
    let cwd = std::env::temp_dir();
    let (code, out, err) = run_for_test(
        &grimble::cli(),
        &["explain", "vet", "refresh", "--text"],
        &cwd,
    );
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.starts_with("grimble vet refresh: "), "{out}");
    assert!(out.contains("\nLearn: grimble tutorial "), "{out}");
}

// frob:ticket 01MAEZ6AQG13BEXVSP0YMH3XW7
// frob:tests crates/grimble/src/explain_cmd.rs::Explain.rule_or_entry
#[test]
fn explain_of_a_word_in_json_carries_its_id_and_page() {
    let cwd = std::env::temp_dir();
    let (code, json, err) = run_for_test(&grimble::cli(), &["explain", "ambient", "--json"], &cwd);
    assert_eq!(code, 0, "{json}{err}");
    let doc: serde_json::Value = serde_json::from_str(&json).expect("json");
    assert_eq!(doc["data"]["id"], "ambient");
    let page = doc["data"]["page"].as_str().expect("page");
    assert!(page.contains("Group:"), "{page}");
    assert!(page.contains("Documented in:"), "{page}");
}
