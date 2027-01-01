//! `grimble status --view vmodel` end to end over a lithos-shaped corpus (vmodel-v2.md 9.2).

// frob:ticket 01M9TZGEY7ZJRXXGXZ6E5P92HT

use std::path::Path;
use std::process::Command;

use gob_cli::run_for_test;
use serde_json::Value;

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let dest = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_tree(&e.path(), &dest);
        } else {
            std::fs::copy(e.path(), dest).unwrap();
        }
    }
}

fn git(dir: &Path, args: &[&str]) {
    let ok = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(args)
        .current_dir(dir)
        .status()
        .unwrap()
        .success();
    assert!(ok, "git {args:?}");
}

fn corpus() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/corpus/vmodel_status");
    copy_tree(&src, dir.path());
    git(dir.path(), &["init", "-q"]);
    git(dir.path(), &["add", "-A"]);
    git(dir.path(), &["commit", "-q", "-m", "base"]);
    dir
}

fn report(dir: &Path) -> Value {
    let (code, out, err) = run_for_test(
        &grimble::cli(),
        &["status", "--view", "vmodel", "--json"],
        dir,
    );
    assert_eq!(code, 0, "{out} {err}");
    let doc: Value = serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out} {err}"));
    doc["data"]["vmodel"].clone()
}

fn node<'a>(v: &'a Value, id: &str) -> &'a Value {
    v["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["id"] == id)
        .unwrap_or_else(|| panic!("no node {id}: {v}"))
}

fn has_finding(v: &Value, rule: &str, node: &str) -> bool {
    v["findings"]
        .as_array()
        .unwrap()
        .iter()
        .any(|f| f["rule"] == rule && f["node"] == node)
}

// frob:tests crates/grimble/tests/it/vmodel_status.rs::states_are_the_weakest_of_own_and_children
#[test]
fn states_are_the_weakest_of_own_and_children() {
    let dir = corpus();
    let v = report(dir.path());
    // Rows with no status read as accepted.
    assert_eq!(node(&v, "req_a")["status"], "accepted");
    // Own evidence resolves, a child's does not: the parent is the weaker.
    let a = node(&v, "req_a");
    assert_eq!(a["own"], "bound");
    assert_eq!(a["children_state"], "missing");
    assert_eq!(a["state"], "missing");
    // A node with no evidence takes its children's state.
    let s = node(&v, "sys_a");
    assert!(s["own"].is_null());
    assert_eq!(s["via_children"], true);
    // Needs have no evidence of their own.
    assert!(node(&v, "need_a")["own"].is_null());
}

// frob:tests crates/grimble/tests/it/vmodel_status.rs::closure_is_transitive_through_same_kind_nesting
#[test]
fn closure_is_transitive_through_same_kind_nesting() {
    let dir = corpus();
    let v = report(dir.path());
    // sys_a satisfies req_a (both requirements): nesting; the need still sees the chain.
    let need = v["needs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["need"] == "need_a")
        .unwrap();
    assert_eq!(need["reqs"], 8);
    assert!(
        node(&v, "req_a")["children"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c == "sys_a")
    );
}

// frob:tests crates/grimble/tests/it/vmodel_status.rs::planned_on_a_stub_target_is_planned_without_vmod004
#[test]
fn planned_on_a_stub_target_is_planned_without_vmod004() {
    let dir = corpus();
    let v = report(dir.path());
    assert_eq!(node(&v, "req_b")["state"], "planned");
    assert!(!has_finding(&v, "VMOD004", "req_b"));
    assert!(has_finding(&v, "VMOD004", "req_d"));
    assert_eq!(node(&v, "req_d")["state"], "missing");
    assert!(
        v["findings"]
            .as_array()
            .unwrap()
            .iter()
            .all(|f| f["severity"] == "advisory")
    );
}

fn finding<'a>(v: &'a Value, rule: &str, node: &str) -> Option<&'a Value> {
    v["findings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["rule"] == rule && f["node"] == node)
}

// frob:ticket 01M9V1R1YK9W8534SXHHY74Q2S
// frob:tests crates/grimble/tests/it/vmodel_status.rs::planned_on_a_missing_target_stays_planned
#[test]
fn planned_on_a_missing_target_stays_planned() {
    let dir = corpus();
    let v = report(dir.path());
    let e = node(&v, "req_e");
    assert_eq!(e["state"], "planned");
    assert_eq!(e["evidence"][0]["state"], "planned");
    for rule in ["VMOD004", "VMOD013", "VMOD020"] {
        assert!(finding(&v, rule, "req_e").is_none(), "{rule}");
    }
    // The stub target of req_b is a planned debt too, not stale.
    assert!(finding(&v, "VMOD013", "req_b").is_none());
}

// frob:ticket 01M9V1R1YK9W8534SXHHY74Q2S
// frob:tests crates/grimble/tests/it/vmodel_status.rs::planned_whose_target_resolves_is_stale_vmod013
#[test]
fn planned_whose_target_resolves_is_stale_vmod013() {
    let dir = corpus();
    let v = report(dir.path());
    // The evidence is real, so the node reads as bound and the marker is the finding.
    assert_eq!(node(&v, "req_f")["state"], "bound");
    let f = finding(&v, "VMOD013", "req_f").expect("VMOD013");
    assert_eq!(f["severity"], "advisory");
    assert_eq!(f["gates"][0], "warn");
    assert_eq!(f["gates"][2], "error");
    assert!(finding(&v, "VMOD020", "req_f").is_none());
}

// frob:ticket 01M9V1R1YK9W8534SXHHY74Q2S
// frob:tests crates/grimble/tests/it/vmodel_status.rs::planned_marker_without_a_ticket_is_advisory_vmod020
#[test]
fn planned_marker_without_a_ticket_is_advisory_vmod020() {
    let dir = corpus();
    let v = report(dir.path());
    // req_b names nothing; req_e names a ticket id; req_g names a task id that no pattern allows yet.
    assert!(finding(&v, "VMOD020", "req_b").is_some());
    assert!(finding(&v, "VMOD020", "req_e").is_none());
    assert!(finding(&v, "VMOD020", "req_g").is_some());
    // A trailing marker still makes the missing target `planned`.
    assert_eq!(node(&v, "req_g")["state"], "planned");
    assert!(finding(&v, "VMOD004", "req_g").is_none());
}

// frob:ticket 01M9V1R1YK9W8534SXHHY74Q2S
// frob:tests crates/grimble/tests/it/vmodel_status.rs::task_id_pattern_accepts_a_configured_task_id
#[test]
fn task_id_pattern_accepts_a_configured_task_id() {
    let dir = corpus();
    let toml = dir.path().join("grimble.toml");
    let mut text = std::fs::read_to_string(&toml).unwrap();
    text.push_str("\n[vmodel]\ntask_id_pattern = \"T[0-9]+\"\n");
    std::fs::write(&toml, text).unwrap();
    let v = report(dir.path());
    assert!(finding(&v, "VMOD020", "req_g").is_none());
    assert!(finding(&v, "VMOD020", "req_b").is_some());
}

// frob:tests crates/grimble/tests/it/vmodel_status.rs::excluded_directories_still_resolve_cited_evidence
#[test]
fn excluded_directories_still_resolve_cited_evidence() {
    let dir = corpus();
    let v = report(dir.path());
    let c = node(&v, "req_c");
    assert_eq!(c["state"], "bound", "{c}");
    assert!(!has_finding(&v, "VMOD004", "req_c"));
}

// frob:tests crates/grimble/tests/it/vmodel_status.rs::default_status_draft_reads_unmarked_rows_as_draft
#[test]
fn default_status_draft_reads_unmarked_rows_as_draft() {
    let dir = corpus();
    let toml = dir.path().join("grimble.toml");
    let mut text = std::fs::read_to_string(&toml).unwrap();
    text.push_str("\n[vmodel]\ndefault_status = \"draft\"\n");
    std::fs::write(&toml, text).unwrap();
    let v = report(dir.path());
    assert_eq!(node(&v, "req_a")["status"], "draft");
    assert!(!has_finding(&v, "VMOD004", "req_d"));
}

// frob:tests crates/grimble/tests/it/vmodel_status.rs::vmodel_flag_is_read_only
#[test]
fn vmodel_flag_is_read_only() {
    let dir = corpus();
    let _ = report(dir.path());
    let out = Command::new("git")
        .args(["status", "--porcelain"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert!(
        out.stdout.is_empty(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

/// The `state` of each node `ids` names in the report `v`, in order.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn states_of(v: &Value, ids: &[&str]) -> Vec<String> {
    ids.iter()
        .map(|id| node(v, id)["state"].as_str().unwrap().to_owned())
        .collect()
}

// frob:ticket 01M9WV4WN6QYQ4NT1TKQBERC9K
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
// frob:tests crates/grimble/tests/it/vmodel_status.rs::case_directory_selector_resolves_by_its_expect_toml
#[test]
fn case_directory_selector_resolves_by_its_expect_toml() {
    let dir = corpus();
    let v = report(dir.path());
    let states = states_of(&v, &["req_h", "req_i", "req_j", "req_k"]);
    assert_eq!(states, ["stub", "bound", "stub", "stub"], "{v}");
}

// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
// frob:tests crates/grimble-check/src/lib.rs::walk_repo_unfiltered
#[test]
fn the_unfiltered_walk_keeps_excluded_files() {
    let dir = corpus();
    let paths: Vec<String> = grimble_check::walk_repo_unfiltered(dir.path())
        .unwrap()
        .into_iter()
        .map(|e| e.path)
        .collect();
    assert!(paths.iter().any(|p| p == "excluded/doc.md"), "{paths:?}");
    assert!(paths.iter().any(|p| p == "design/m.grmb"), "{paths:?}");
}

// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
// frob:tests crates/grimble-check/src/lib.rs::vmodel_report
// frob:tests crates/grimble-bind/src/vmodel_status.rs::report
// frob:tests crates/grimble/src/vmodel_view.rs::data
#[test]
fn the_library_report_and_its_view_agree_with_the_cli() {
    let dir = corpus();
    let report = grimble_check::vmodel_report(dir.path()).unwrap();
    let view = grimble::vmodel_view::data(&report);
    let a = view.nodes.iter().find(|n| n.id == "req_a").expect("req_a");
    assert_eq!(a.status, "accepted");
    assert_eq!(a.own.as_deref(), Some("bound"));
    assert_eq!(a.state, "missing");
    let c = view.nodes.iter().find(|n| n.id == "req_c").expect("req_c");
    assert_eq!(c.state, "bound");
    let need = view
        .needs
        .iter()
        .find(|n| n.need == "need_a")
        .expect("need_a");
    assert_eq!(need.reqs, 8);
    assert!(view.findings.iter().all(|f| f.gates.len() == 3));
}

// frob:ticket 01MA11WZHFXF06BCZYZ96J0W3N
// frob:tests crates/grimble/src/vmodel_view.rs::data
#[test]
fn each_node_shows_the_level_its_evidence_is_owed_at() {
    let dir = corpus();
    let v = report(dir.path());
    assert_eq!(node(&v, "need_a")["owes"]["reach"], "none");
    assert_eq!(node(&v, "req_a")["owes"]["reach"], "acceptance");
    assert_eq!(
        node(&v, "req_a")["owes"]["test_level"],
        "customer_test_plan"
    );
    assert_eq!(node(&v, "sys_a")["owes"]["reach"], "system");
    assert_eq!(node(&v, "des_a")["owes"]["reach"], "subsystem");
    assert_eq!(node(&v, "comp_a")["owes"]["level"], "component_design");
    assert_eq!(node(&v, "comp_a")["owes"]["reach"], "component");
}

// frob:ticket 01MA0ZVHA532NBG78VBJF9B0DR
// frob:tests crates/grimble-bind/src/vmodel_status.rs::has_test_unit
#[test]
fn a_cited_test_that_asserts_nothing_is_missing_not_bound() {
    let dir = corpus();
    let v = report(dir.path());
    // tests/t.rs::asserts_nothing is a test unit with no assertion: it does not count.
    let l = node(&v, "req_l");
    assert_eq!(l["state"], "missing", "{l}");
    assert!(has_finding(&v, "VMOD004", "req_l"));
    // tests/t.rs::it_works asserts: the same shape of row is bound.
    assert_eq!(node(&v, "req_f")["own"], "bound");
}

// frob:ticket 01MA546EEC2WNJP572DX5JAHSV
fn with_spec_over_verified_child() -> tempfile::TempDir {
    let dir = corpus();
    let m = dir.path().join("design/m.grmb");
    let mut text = std::fs::read_to_string(&m).unwrap();
    text.push_str(
        "\nartifact sys_z : system_spec { satisfies need_b; }\n\
         artifact des_z : system_design { satisfies sys_z; verified_by \"tests/t.rs::it_works\"; }\n",
    );
    std::fs::write(&m, text).unwrap();
    dir
}

// frob:tests crates/grimble-bind/src/vmodel_status.rs::takes_children
#[test]
fn narrowing_is_off_by_default_and_the_view_lists_what_would_flip() {
    let dir = with_spec_over_verified_child();
    let v = report(dir.path());
    assert_eq!(node(&v, "sys_z")["state"], "bound");
    assert_eq!(node(&v, "sys_z")["via_children"], true);
    let flips = v["would_flip"].as_array().unwrap();
    assert!(
        flips
            .iter()
            .any(|f| f["node"] == "sys_z" && f["from"] == "bound" && f["to"] == "missing"),
        "{flips:?}"
    );
    // The need above follows its weaker child.
    assert!(flips.iter().any(|f| f["node"] == "need_b"), "{flips:?}");
}

// frob:tests crates/grimble-bind/src/vmodel_status.rs::settle
#[test]
fn with_narrowing_on_a_spec_with_verified_children_and_no_evidence_is_missing() {
    let dir = with_spec_over_verified_child();
    let toml = dir.path().join("grimble.toml");
    let mut t = std::fs::read_to_string(&toml).unwrap();
    t.push_str("\n[vmodel]\nnarrow_via_children = true\n");
    std::fs::write(&toml, t).unwrap();
    let v = report(dir.path());
    let z = node(&v, "sys_z");
    assert_eq!(z["state"], "missing");
    assert_eq!(z["via_children"], false);
    assert_eq!(z["children_state"], "bound");
    assert!(v["would_flip"].as_array().unwrap().is_empty());
    // The need above still reads its children (it owes nothing of its own).
    assert_eq!(node(&v, "need_b")["via_children"], true);
}

/// The report of the corpus with `extra` appended to its `grimble.toml`.
fn report_with_toml(extra: &str) -> Value {
    let dir = corpus();
    let path = dir.path().join("grimble.toml");
    let mut t = std::fs::read_to_string(&path).unwrap();
    t.push_str(extra);
    std::fs::write(path, t).unwrap();
    report(dir.path())
}

// frob:ticket 01MB783XW4BFCTK0GFCN1678V2
// frob:tests crates/grimble-bind/src/vmodel_status.rs::case_path_state
#[test]
fn a_case_counts_for_status_only_when_a_declared_runner_selects_it() {
    let v = report_with_toml(
        "\n[[evidence.runner]]\ncases = \"cases/real*/expect.toml\"\nunit = \"tests/t.rs::run\"\n",
    );
    let states = states_of(&v, &["req_h", "req_i"]);
    // The stub case no runner selects is uncounted (missing); the real one is bound, via its runner.
    assert_eq!(states, ["missing", "bound"], "{v}");
    let item = &node(&v, "req_i")["evidence"][0];
    assert_eq!(
        item["runners"],
        serde_json::json!(["tests/t.rs::run"]),
        "{v}"
    );
}

// frob:ticket 01MB783XW4BFCTK0GFCN1678V2
// frob:tests crates/grimble-bind/src/vmodel_status.rs::case_path_state
#[test]
fn a_runner_that_selects_the_stub_keeps_it_a_stub_and_leaves_the_real_case_unselected() {
    let v = report_with_toml(
        "\n[[evidence.runner]]\ncases = \"cases/stub*/expect.toml\"\nunit = \"tests/t.rs::run\"\n",
    );
    assert_eq!(
        states_of(&v, &["req_h", "req_i"]),
        ["stub", "missing"],
        "{v}"
    );
    assert!(
        node(&v, "req_h")["evidence"][0].get("runners").is_none(),
        "{v}"
    );
}
