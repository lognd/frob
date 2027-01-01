//! `grimble status --view plan` end to end over a two-slice plan file (work-truth.md slice W3).

// frob:ticket 01MA4K30RQS3DA18KHFX5Q859P

use gob_cli::run_for_test;
use serde_json::Value;

const MODEL: &str = "grimble = \"2\";\nmodule m;\n\nuse \"plan/*.grmb\";\n";
const PLAN: &str = "grimble = \"2\";\npart of m;\n\nartifact s_a : component_design {\n  ref \"x.md\";\n  delivers rule FLOW006;\n  delivers keyword surface;\n  size S;\n  lane E;\n}\n\nartifact s_b : component_design {\n  ref \"x.md\";\n  after s_a;\n  delivers rule NOPE999;\n  delivers verb \"frob stale\";\n}\n\nartifact s_c : component_design {\n  ref \"x.md\";\n  after s_b;\n}\n\nartifact s_d : component_design {\n  ref \"x.md\";\n  delivers verb \"grimble status\";\n  delivers config_key \"grimble.accept_max_days\";\n  delivers verb \"grimble nonesuch\";\n}\n";

// frob:tests crates/grimble/tests/it/plan_status.rs::the_plan_view_reports_probes_and_build_order
#[test]
fn the_plan_view_reports_probes_and_build_order() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("design/plan")).unwrap();
    std::fs::write(dir.path().join("design/model.grmb"), MODEL).unwrap();
    std::fs::write(dir.path().join("design/plan/p.grmb"), PLAN).unwrap();
    let (code, out, err) = run_for_test(
        &grimble::cli(),
        &["status", "--view", "plan", "--json"],
        dir.path(),
    );
    assert_eq!(code, 0, "{out} {err}");
    let doc: Value = serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out} {err}"));
    let items = doc["data"]["plan"]["items"].as_array().unwrap();
    let state = |n: &str| {
        items
            .iter()
            .find(|i| i["item"] == n)
            .unwrap_or_else(|| panic!("no {n}: {items:?}"))
    };
    assert_eq!(state("s_a")["state"], "built");
    assert_eq!(state("s_b")["state"], "planned");
    assert_eq!(state("s_b")["waiting_on"].as_array().unwrap().len(), 0);
    assert_eq!(state("s_c")["state"], "no-delivers");
    assert_eq!(state("s_c")["waiting_on"][0], "s_b");
    // frob:ticket 01MA4Z976JVZTWG66JETDH9PBC
    assert_eq!(state("s_d")["state"], "planned");
    let probes: Vec<&str> = state("s_d")["probes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p.as_str().unwrap())
        .collect();
    assert_eq!(
        probes,
        [
            "verb grimble status: found",
            "config_key grimble.accept_max_days: found",
            "verb grimble nonesuch: absent"
        ]
    );
    let advice = doc["data"]["plan"]["advisories"].as_array().unwrap();
    assert_eq!(advice.len(), 1, "{advice:?}");
    assert!(advice[0].as_str().unwrap().contains("s_c"));
}

/// A repository with the two-plan fixture of the view test.
fn plan_repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("design/plan")).unwrap();
    std::fs::write(dir.path().join("design/model.grmb"), MODEL).unwrap();
    std::fs::write(dir.path().join("design/plan/p.grmb"), PLAN).unwrap();
    dir
}

// frob:ticket 01MB8Z5H4EK1HEBHN8RMAJCCNP
// frob:tests crates/grimble/tests/it/plan_status.rs::docs_plan_prints_the_slice_table_as_markdown
#[test]
fn docs_plan_prints_the_slice_table_as_markdown() {
    let dir = plan_repo();
    let (code, out, err) = run_for_test(&grimble::cli(), &["docs", "plan", "p"], dir.path());
    assert_eq!(code, 0, "{out} {err}");
    assert!(out.contains("| s_a | built | E | S | - | - | 0 |"), "{out}");
}

// frob:ticket 01MB8Z5H4EK1HEBHN8RMAJCCNP
// frob:tests crates/grimble/tests/it/plan_status.rs::docs_plan_refuses_an_unknown_plan_and_names_the_known_ones
#[test]
fn docs_plan_refuses_an_unknown_plan_and_names_the_known_ones() {
    let dir = plan_repo();
    let (code, out, err) = run_for_test(&grimble::cli(), &["docs", "plan", "nope"], dir.path());
    assert_ne!(code, 0, "{out}");
    assert!(
        format!("{out}{err}").contains("plan files with items: p"),
        "{out} {err}"
    );
}
