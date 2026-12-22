//! `frob explain` end to end: the embedded page equals the generated one, unknown ids exit 2.

// frob:ticket 01M3ZX7ZD77ZW385N5B992NX3A

use std::path::Path;

use gob_cli::run_for_test;

fn page_on_disk(id: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/reference/rules")
        .join(format!("{id}.md"));
    std::fs::read_to_string(path).expect("generated page")
}

// frob:tests crates/frob/src/explain_cmd.rs::Explain
#[test]
fn explain_prints_the_embedded_page_matching_the_generated_one() {
    let cwd = std::env::temp_dir();
    let cli = frob_cli::cli();
    let (code, stdout, _) = run_for_test(&cli, &["explain", "TODO001", "--text"], &cwd);
    assert_eq!(code, 0, "{stdout}");
    let page = stdout
        .trim_end()
        .strip_suffix("next: frob check")
        .expect("a rule page ends in its next step");
    assert_eq!(page.trim_end(), page_on_disk("TODO001").trim_end());
    let (code, json, _) = run_for_test(&cli, &["explain", "todo001", "--json"], &cwd);
    assert_eq!(code, 0, "{json}");
    let doc: serde_json::Value = serde_json::from_str(&json).expect("json");
    assert_eq!(doc["data"]["id"], "TODO001");
    assert_eq!(
        doc["data"]["page"].as_str().expect("page"),
        page_on_disk("TODO001")
    );
}

// frob:tests crates/frob/src/explain_cmd.rs::Explain
#[test]
fn explain_of_an_unknown_id_suggests_the_closest_and_exits_2() {
    let cwd = std::env::temp_dir();
    let cli = frob_cli::cli();
    let (code, stdout, stderr) = run_for_test(&cli, &["explain", "TODO00", "--text"], &cwd);
    assert_eq!(code, 2, "{stdout}{stderr}");
    let all = format!("{stdout}{stderr}");
    assert!(
        all.contains("did you mean") && all.contains("TODO001"),
        "{all}"
    );
}

// frob:ticket 01MA5Z10HQF3R5F20KT32PMFZ7
// frob:tests crates/frob/src/explain_cmd.rs::Explain
#[test]
fn explain_of_an_error_code_names_frob_init_as_the_next_step() {
    let cwd = std::env::temp_dir();
    let (code, json, _) = run_for_test(
        &frob_cli::cli(),
        &["explain", "E-NO-CONFIG", "--json"],
        &cwd,
    );
    assert_eq!(code, 0, "{json}");
    let doc: serde_json::Value = serde_json::from_str(&json).expect("json");
    let page = doc["data"]["page"].as_str().expect("page");
    assert!(
        page.contains("Next: frob init\nLearn: frob tutorial first"),
        "{page}"
    );
    assert_eq!(doc["next_command"]["verb"][0], "init", "{doc}");
}

// frob:ticket 01MA5Z10HQF3R5F20KT32PMFZ7
// frob:tests crates/frob/src/explain_cmd.rs::Explain
#[test]
fn explain_of_a_verb_prints_its_breadcrumbs_and_ends_in_its_example() {
    let cwd = std::env::temp_dir();
    let (code, out, err) = run_for_test(&frob_cli::cli(), &["explain", "land", "--text"], &cwd);
    assert_eq!(code, 0, "{out}{err}");
    for line in [
        "frob land: ",
        "Next: frob ",
        "Learn: frob tutorial ",
        "Example: frob land",
    ] {
        assert!(out.contains(line), "{line}: {out}");
    }
    let last = out.trim_end().lines().last().unwrap_or_default();
    assert!(last.starts_with("next: frob land"), "{out}");
}

// frob:ticket 01MA5Z10HQF3R5F20KT32PMFZ7
// frob:tests crates/frob/src/explain_cmd.rs::Explain
#[test]
fn explain_of_a_mistyped_verb_offers_it_as_the_next_command() {
    let cwd = std::env::temp_dir();
    let (code, json, _) = run_for_test(&frob_cli::cli(), &["explain", "lnad", "--json"], &cwd);
    assert_eq!(code, 2, "{json}");
    let doc: serde_json::Value = serde_json::from_str(&json).expect("json");
    assert_eq!(doc["error"]["next_command"]["args"][0], "land", "{doc}");
}

// frob:ticket 01MA5Z17XE8CJTEA2E22NTKGVJ
// frob:tests crates/frob/src/explain_cmd.rs::Explain
#[test]
fn explain_of_the_land_loop_codes_names_test_and_work() {
    let cwd = std::env::temp_dir();
    for (code_id, next) in [
        ("E-EVIDENCE-MISSING", "Next: frob test run --base <ref>"),
        ("E-LAND-NOT-LEASED", "Next: frob work <ticket>"),
    ] {
        let (code, json, _) = run_for_test(&frob_cli::cli(), &["explain", code_id, "--json"], &cwd);
        assert_eq!(code, 0, "{code_id}: {json}");
        let doc: serde_json::Value = serde_json::from_str(&json).expect("json");
        let page = doc["data"]["page"].as_str().expect("page");
        assert!(page.contains(next), "{code_id}: {page}");
    }
}
