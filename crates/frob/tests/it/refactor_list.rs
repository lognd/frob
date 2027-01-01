//! `frob refactor list`: one fixture with one of each pin, the JSON schema, the pin-free case, `manual` for an
//! unresolved reference, and the Q1 digest question of docs/design/shared/refactoring.md.
// frob:ticket 01MA76D9J4Q0P1D1T10CXFQRVP

use std::path::Path;

use serde_json::Value;

use crate::common;

const UTIL: &str = "// frob:accept DOC001 fixture\n// frob:doc docs/guide.md#greeting\npub fn helper(x: u32) -> u32 {\n    x + 1\n}\n";
const MODEL: &str = "grimble = \"2\";\nmodule fixture;\n\nnode core : trusted {\n  kind component;\n  clearance Internal;\n  owns \"src/**\";\n  accept CAP001 for env.read at \"src/util.rs::helper\" ticket=\"~AAAAAAA\" owner=lognd until=2027-01-01 because=\"fixture\";\n  may env.read at \"src/util.rs\" because=\"fixture grant\";\n}\n";

pub(crate) fn write(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
    std::fs::write(path, text).expect("write");
}

/// Run `frob` without any lease set-up.
pub(crate) fn frob_raw(dir: &Path, args: &[&str]) -> (i32, String) {
    let (code, out, err) = gob_cli::run_for_test(&frob_cli::cli(), args, dir);
    (code, format!("{out}{err}"))
}

// frob:ticket 01MAKA8ZH3PHQ28AT7H05E6Z64
/// Lease a ticket scoped `**` for this checkout, once, so `--apply` finds the lease it requires.
pub(crate) fn lease_everything(dir: &Path) {
    let marker = dir.join(".git").join("frob-test-leased");
    if marker.exists() {
        return;
    }
    lease_new_ticket(dir);
    std::fs::write(marker, "x").expect("marker");
}

// frob:ticket 01MAKA8ZH3PHQ28AT7H05E6Z64
/// File a ticket scoped `**` and start work on it here.
fn lease_new_ticket(dir: &Path) {
    let made = ok_raw(
        dir,
        &[
            "--json",
            "ticket",
            "new",
            "--title",
            "lease",
            "--scope",
            "**",
            "--points",
            "1",
            "--acceptance",
            "done",
            "--standalone",
            "--reason",
            "fixture",
        ],
    );
    let id = serde_json::from_str::<Value>(&made).expect("json")["data"]["id"]
        .as_str()
        .expect("id")
        .to_owned();
    ok_raw(dir, &["work", "--here", &id]);
}

fn ok_raw(dir: &Path, args: &[&str]) -> String {
    let (code, text) = frob_raw(dir, args);
    assert_eq!(code, 0, "{args:?}: {text}");
    text
}

/// Run `frob`; an `--apply` run first leases the checkout (see [`lease_everything`]).
pub(crate) fn frob(dir: &Path, args: &[&str]) -> (i32, String) {
    if args.contains(&"--apply") {
        lease_everything(dir);
    }
    frob_raw(dir, args)
}

pub(crate) fn ok(dir: &Path, args: &[&str]) -> String {
    let (code, text) = frob(dir, args);
    assert_eq!(code, 0, "{args:?}: {text}");
    text
}

/// A repository holding one pin of each kind that names `src/util.rs`.
pub(crate) fn fixture() -> tempfile::TempDir {
    let dir = common::git_repo();
    let r = dir.path();
    write(
        r,
        "frob.toml",
        "[evidence]\nattesters = [\"test@example.com\"]\n\n[tickets]\nref_mode = \"trunk\"\n",
    );
    write(r, "src/util.rs", UTIL);
    write(
        r,
        "src/util_test.rs",
        "// frob:tests src/util.rs::helper\n#[test]\nfn t() {}\n",
    );
    write(r, "docs/guide.md", "# Guide\n\n## Greeting\n\nHi.\n");
    write(
        r,
        "docs/other.md",
        "# Other\n\nSee [the guide](guide.md).\n",
    );
    write(r, "design/model.grmb", MODEL);
    let key = "0".repeat(64);
    write(
        r,
        "frob-baseline.toml",
        &format!(
            "version = 2\n\n[frob.DOC001]\nreason = \"fixture\"\nticket = \"~AAAAAAA\"\nfindings = [\n  \"{key}  src/util.rs::helper missing doc\",\n]\n"
        ),
    );
    common::commit_all(r);
    ok(r, &["ack", "--all", "--reason", "fixture"]);
    ok(
        r,
        &[
            "approve",
            "accept:src/util.rs:DOC001",
            "--override-self",
            "fixture",
        ],
    );
    ok(
        r,
        &[
            "ticket",
            "new",
            "--title",
            "t",
            "--scope",
            "src/**",
            "--acceptance",
            "done",
            "--standalone",
            "--reason",
            "fixture",
        ],
    );
    dir
}

fn impact(dir: &Path, target: &str) -> Value {
    let text = ok(dir, &["--json", "refactor", "list", target]);
    let v: Value = serde_json::from_str(&text).unwrap_or_else(|e| panic!("not JSON ({e}): {text}"));
    v["data"].clone()
}

fn rows(data: &Value) -> Vec<(u64, String, String)> {
    let mut v: Vec<_> = data["pins"]
        .as_array()
        .expect("pins")
        .iter()
        .map(|p| {
            (
                p["row"].as_u64().expect("row"),
                p["kind"].as_str().expect("kind").to_owned(),
                p["effect"].as_str().expect("effect").to_owned(),
            )
        })
        .collect();
    v.dedup();
    v
}

// frob:tests crates/frob/src/refactor_cmd.rs::RefactorList
#[test]
fn a_file_with_one_of_each_pin_lists_exactly_those_rows() {
    let dir = fixture();
    let data = impact(dir.path(), "src/util.rs");
    assert_eq!(data["pin_free"], false);
    let kinds: std::collections::BTreeSet<(u64, String)> =
        rows(&data).into_iter().map(|(r, k, _)| (r, k)).collect();
    let want: std::collections::BTreeSet<(u64, String)> = [
        (2, "frob:tests"),
        (3, "frob:doc"),
        (4, "lock"),
        (6, "owns"),
        (7, "accept"),
        (7, "approval"),
        (7, "grant"),
        (8, "ticket-scope"),
        (9, "baseline"),
    ]
    .into_iter()
    .map(|(r, k)| (r, k.to_owned()))
    .collect();
    assert_eq!(kinds, want, "{data:#}");
    for p in data["pins"].as_array().expect("pins") {
        assert!(!p["fix"].as_str().expect("fix").is_empty(), "{p}");
    }
}

// frob:tests crates/frob/src/refactor_cmd.rs::RefactorList
#[test]
fn a_moved_markdown_page_lists_the_links_that_name_it() {
    let dir = fixture();
    let data = impact(dir.path(), "docs/guide.md");
    let link = data["pins"]
        .as_array()
        .expect("pins")
        .iter()
        .find(|p| p["row"] == 12)
        .unwrap_or_else(|| panic!("no doc-link row: {data:#}"));
    assert_eq!(link["file"], "docs/other.md");
    assert_eq!(link["effect"], "rewrite");
}

// frob:tests crates/frob/src/refactor_cmd.rs::ImpactData
#[test]
fn the_json_validates_against_its_generated_schema() {
    let dir = fixture();
    let data = impact(dir.path(), "src/util.rs");
    assert!(impact_validator().is_valid(&data), "{data:#}");
}

fn impact_validator() -> jsonschema::Validator {
    let schema = serde_json::to_value(schemars::schema_for!(frob_cli::refactor_cmd::ImpactData))
        .expect("schema value");
    jsonschema::validator_for(&schema).expect("schema compiles")
}

// frob:tests crates/frob/src/refactor_cmd.rs::ImpactData
#[test]
fn the_json_names_its_schema() {
    let dir = fixture();
    let data = impact(dir.path(), "src/util.rs");
    assert_eq!(data["schema"], "frob.refactor.list/1");
}

// frob:tests crates/frob/src/refactor_cmd.rs::RefactorList
#[test]
fn a_pin_free_path_says_plain_git_mv_is_enough_and_points_on() {
    let dir = fixture();
    write(dir.path(), "tools/lonely.rs", "pub fn lonely() {}\n");
    let text = ok(
        dir.path(),
        &["--text", "refactor", "list", "tools/lonely.rs"],
    );
    assert!(text.contains("no pins; plain `git mv` is enough"), "{text}");
    assert!(text.contains("next:"), "{text}");
    let data = impact(dir.path(), "tools/lonely.rs");
    assert_eq!(data["pin_free"], true);
}

// frob:tests crates/frob/src/refactor_tests.rs::tests_pins
#[test]
fn an_unresolved_reference_is_manual() {
    let dir = fixture();
    write(
        dir.path(),
        "src/ghost_test.rs",
        "// frob:tests src/gone.rs::nothing\n#[test]\nfn g() {}\n",
    );
    let data = impact(dir.path(), "src/gone.rs");
    let manual = rows(&data)
        .into_iter()
        .any(|(r, _, e)| r == 2 && e == "manual");
    assert!(manual, "{data:#}");
}

// frob:tests crates/frob/src/refactor_cmd.rs::refuse
#[test]
fn a_target_outside_the_repo_is_refused_with_a_remedy() {
    let dir = fixture();
    let (code, text) = frob(dir.path(), &["refactor", "list", "../elsewhere.rs"]);
    assert_ne!(code, 0, "{text}");
    assert!(text.contains("E-REFACTOR-TARGET"), "{text}");
}

/// The digests of `src/a.rs::name` in a repository holding `text` at `path`.
fn digests_at(path: &str, name: &str, text: &str) -> gob_symbols::Digests {
    let dir = common::git_repo();
    write(dir.path(), path, text);
    common::commit_all(dir.path());
    let inputs = frob_ack::Inputs::collect(dir.path()).expect("collect");
    let sym = gob_symbols::Symref::parse(&format!("{path}::{name}")).expect("symref");
    inputs.graph.get(&sym).expect("symbol").digests
}

// Q1 of docs/design/shared/refactoring.md: do the facet digests hash the symbol's own name or path?
// frob:tests crates/frob/src/refactor_pins.rs::lock_effect
#[test]
fn facet_digests_ignore_the_path_and_the_contract_ignores_the_name() {
    let src = "pub fn helper(x: u32) -> u32 {\n    x + 1\n}\n";
    let here = digests_at("src/a.rs", "helper", src);
    let there = digests_at("deep/moved/a.rs", "helper", src);
    assert_eq!(here, there, "a pure move must change no facet");
    let renamed = digests_at("src/a.rs", "assist", &src.replace("helper", "assist"));
    assert_eq!(here.contract, renamed.contract, "contract is name-erased");
    println!(
        "Q1 rename: sig same={} body same={} doc same={} attr same={}",
        here.sig == renamed.sig,
        here.body == renamed.body,
        here.doc == renamed.doc,
        here.attr == renamed.attr
    );
}

/// A repo whose history has `a` and `b` always changing together and `c` alone.
fn cochange_repo() -> tempfile::TempDir {
    let dir = common::git_repo();
    let r = dir.path();
    write(r, "frob.toml", "[tickets]\nref_mode = \"trunk\"\n");
    for i in 0..4 {
        write(r, "crates/a/src/lib.rs", &format!("// {i}\n"));
        write(r, "crates/b/src/lib.rs", &format!("// {i}\n"));
        common::commit_all(r);
    }
    for i in 0..4 {
        write(r, "crates/c/src/lib.rs", &format!("// {i}\n"));
        common::commit_all(r);
    }
    dir
}

// frob:ticket 01MAJWJCSHH36QXRXWTBYC4X41
// frob:tests crates/frob/src/refactor_cmd.rs::RefactorList
#[test]
fn cochange_lists_the_pair_that_always_changes_together_and_not_the_loner() {
    let dir = cochange_repo();
    let text = ok(
        dir.path(),
        &[
            "--json",
            "refactor",
            "list",
            "--cochange",
            "--support",
            "2",
            "--min-lift",
            "1",
        ],
    );
    let v: Value = serde_json::from_str(&text).expect("json");
    let pairs = v["data"]["cochange"].as_array().expect("pairs");
    assert_eq!(pairs.len(), 1, "{text}");
    assert_eq!(
        (pairs[0]["a"].as_str(), pairs[0]["b"].as_str()),
        (Some("a"), Some("b"))
    );
    assert_eq!(pairs[0]["percent"], 100);
    assert_eq!(pairs[0]["together"], 4);
    assert_eq!(pairs[0]["lift"], 2.0);
    assert_eq!(pairs[0]["ripple"], false);
    assert!(impact_validator().is_valid(&v["data"]), "{text}");
    let pretty = ok(
        dir.path(),
        &[
            "--text",
            "refactor",
            "list",
            "--cochange",
            "--support",
            "2",
            "--min-lift",
            "1",
            "--window",
            "all",
        ],
    );
    assert!(pretty.contains("100% a + b"), "{pretty}");
    assert!(pretty.contains("lift 2.00"), "{pretty}");
    assert!(pretty.contains("next:"), "{pretty}");
}

// frob:ticket 01MAJWJCSHH36QXRXWTBYC4X41
// frob:tests crates/frob/src/refactor_cmd.rs::RefactorList
#[test]
fn cochange_refuses_a_target_and_a_zero_threshold_and_needs_one_or_the_other() {
    let dir = cochange_repo();
    let r = dir.path();
    for args in [
        &["refactor", "list", "--cochange", "crates/a/src/lib.rs"][..],
        &["refactor", "list", "--cochange", "--threshold", "0"][..],
        &["refactor", "list", "--cochange", "--window", "0"][..],
        &["refactor", "list", "--cochange", "--window", "some"][..],
        &["refactor", "list"][..],
    ] {
        let (code, text) = frob(r, args);
        assert_eq!(code, 2, "{args:?}: {text}");
    }
}

// frob:ticket 01MAJWJCSHH36QXRXWTBYC4X41
// frob:tests crates/frob/src/refactor_cmd.rs::RefactorList
#[test]
fn cochange_threshold_filters_and_help_names_the_flag() {
    let dir = cochange_repo();
    let r = dir.path();
    let text = ok(
        r,
        &[
            "--json",
            "refactor",
            "list",
            "--cochange",
            "--support",
            "2",
            "--min-lift",
            "1",
            "--window",
            "2",
        ],
    );
    let v: Value = serde_json::from_str(&text).expect("json");
    assert_eq!(
        v["data"]["cochange"].as_array().map(Vec::len),
        Some(0),
        "{text}"
    );
    let help = frob(r, &["refactor", "list", "--help"]).1;
    for flag in [
        "--cochange",
        "--threshold",
        "--window",
        "--support",
        "--min-lift",
    ] {
        assert!(help.contains(flag), "{flag}: {help}");
    }
    let defaults = ok(r, &["--json", "refactor", "list", "--cochange"]);
    let v: Value = serde_json::from_str(&defaults).expect("json");
    assert_eq!(
        v["data"]["cochange"].as_array().map(Vec::len),
        Some(0),
        "eight transactions are under the default support of 10: {defaults}"
    );
}

// frob:ticket 01MB9EGC623J4C0Z7DHGMWD1BZ
// frob:tests crates/frob/src/refactor_cmd.rs::RefactorList
#[test]
fn hotspots_rank_files_by_transactions_times_lines_with_a_concentration_line() {
    let dir = cochange_repo();
    let text = ok(dir.path(), &["--json", "refactor", "list", "--hotspots"]);
    let v: Value = serde_json::from_str(&text).expect("json");
    let report = &v["data"]["hotspots"];
    assert_eq!(report["files"], 4, "{text}");
    let top = report["top"].as_array().expect("top");
    assert_eq!(top.len(), 4, "{text}");
    assert_eq!(top[0]["transactions"], 4);
    assert_eq!(top[0]["lines"], 1);
    assert_eq!(top[0]["score"], 4);
    assert_eq!(report["top_files"], 1);
    assert_eq!(report["top_share_percent"], 28);
    assert!(impact_validator().is_valid(&v["data"]), "{text}");
    let pretty = ok(
        dir.path(),
        &[
            "--text",
            "refactor",
            "list",
            "--hotspots",
            "--window",
            "all",
        ],
    );
    assert!(pretty.contains("concentration:"), "{pretty}");
    assert!(pretty.contains("crates/a/src/lib.rs"), "{pretty}");
    assert!(pretty.contains("next:"), "{pretty}");
}

// frob:ticket 01MB9EGC623J4C0Z7DHGMWD1BZ
// frob:tests crates/frob/src/refactor_cmd.rs::RefactorList
#[test]
fn hotspots_refuse_a_target_and_cochange_together() {
    let dir = cochange_repo();
    for args in [
        &["refactor", "list", "--hotspots", "crates/a/src/lib.rs"][..],
        &["refactor", "list", "--hotspots", "--cochange"][..],
    ] {
        let (code, text) = frob(dir.path(), args);
        assert_eq!(code, 2, "{args:?}: {text}");
    }
}

// frob:ticket 01MB9EGC623J4C0Z7DHGMWD1BZ
// frob:tests crates/frob/src/refactor_cmd.rs::RefactorList
#[test]
fn cochange_floors_typed_with_hotspots_are_refused_with_a_next_step() {
    let dir = cochange_repo();
    for flag in [
        &["--threshold", "50"][..],
        &["--support", "3"][..],
        &["--min-lift", "2"][..],
    ] {
        let mut args = vec!["refactor", "list", "--hotspots"];
        args.extend_from_slice(flag);
        let (code, text) = frob(dir.path(), &args);
        assert_eq!(code, 2, "{args:?}: {text}");
        assert!(text.contains("E-USAGE"), "{args:?}: {text}");
        assert!(text.contains("--cochange"), "{args:?}: {text}");
    }
}
