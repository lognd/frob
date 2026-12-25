//! `frob refactor rename`: the plan leaves the tree alone, `--apply` rewrites the `frob:tests` and accept-at pins of a
//! renamed symbol, lock rows are `reapprove`, `--source-done` rekeys baseline keys, and every ambiguity or mismatch is a
//! refusal with a breadcrumb (docs/design/shared/refactoring.md, slice R5).
// frob:ticket 01MAJWJGXCN5EK8F00SPNPKR4S

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;

use super::refactor_list::{fixture, frob, ok, write};
use crate::common;

/// Every file of the working tree except `.git` and the ledger cache, as path to text.
fn tree(root: &Path) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in gob_fs::dir_entries(&dir).expect("dir") {
            let path = entry.path();
            let rel_path = path.strip_prefix(root).expect("under root");
            if rel_path == Path::new(".git") || rel_path == Path::new(".frob") {
                continue;
            }
            if path.is_dir() {
                stack.push(path);
            } else if let Ok(text) = std::fs::read_to_string(&path) {
                out.insert(rel_path.to_string_lossy().replace('\\', "/"), text);
            }
        }
    }
    out
}

fn read(root: &Path, rel: &str) -> String {
    std::fs::read_to_string(root.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

fn plan_json(dir: &Path, extra: &[&str], from: &str, new: &str) -> Value {
    let mut args = vec!["--json", "refactor", "rename", from, new];
    args.extend_from_slice(extra);
    let text = ok(dir, &args);
    serde_json::from_str::<Value>(&text).expect("json")["data"].clone()
}

fn steps<'a>(data: &'a Value, class: &str) -> Vec<&'a Value> {
    data["steps"]
        .as_array()
        .expect("steps")
        .iter()
        .filter(|s| s["class"] == class)
        .collect()
}

fn refused(dir: &Path, args: &[&str], code: i32, want: &str) {
    let mut a = vec!["refactor", "rename"];
    a.extend_from_slice(args);
    let (got, text) = frob(dir, &a);
    assert_eq!(got, code, "{args:?}: {text}");
    assert!(text.contains(want), "{args:?} wants {want}: {text}");
    assert!(text.contains("frob refactor"), "breadcrumb missing: {text}");
}

// frob:tests crates/frob/src/refactor_rename.rs::RefactorRename
#[test]
fn the_plan_lists_rewrites_and_reapprove_rows_and_leaves_the_tree_alone() {
    let dir = fixture();
    let before = tree(dir.path());
    let data = plan_json(dir.path(), &[], "src/util.rs::helper", "assist");
    assert_eq!(data["schema"], "frob.refactor.rename/1", "{data:#}");
    assert_eq!(data["new_symbol"], "src/util.rs::assist", "{data:#}");
    assert_eq!(data["applied"], false, "{data:#}");
    let files: Vec<&str> = steps(&data, "rewrite")
        .iter()
        .map(|s| s["file"].as_str().expect("file"))
        .collect();
    assert!(files.contains(&"src/util_test.rs"), "{files:?}");
    assert!(files.contains(&"design/model.grmb"), "{files:?}");
    let lock = steps(&data, "rekey");
    assert!(
        lock.iter()
            .any(|s| s["kind"] == "lock" && s["status"] == "deferred"),
        "the row is carried once the source is renamed: {data:#}"
    );
    assert!(
        steps(&data, "rekey")
            .iter()
            .any(|s| s["kind"] == "baseline" && s["status"] == "deferred"),
        "{data:#}"
    );
    assert_eq!(tree(dir.path()), before, "a plan must not write");
}

// frob:tests crates/frob/src/refactor_rename.rs::RefactorRename
#[test]
fn apply_rewrites_the_tests_and_accept_pins_and_never_touches_source_or_lock() {
    let dir = fixture();
    let r = dir.path();
    let lock = read(r, "frob.lock");
    let data = plan_json(r, &["--apply"], "src/util.rs::helper", "assist");
    assert_eq!(data["applied"], true, "{data:#}");
    assert!(read(r, "src/util_test.rs").contains("frob:tests src/util.rs::assist"));
    let model = read(r, "design/model.grmb");
    assert!(model.contains("at \"src/util.rs::assist\""), "{model}");
    assert!(
        model.contains("may env.read at \"src/util.rs\""),
        "a grant is never edited: {model}"
    );
    assert!(
        read(r, "src/util.rs").contains("pub fn helper"),
        "the editor renames code"
    );
    assert_eq!(
        read(r, "frob.lock"),
        lock,
        "lock rows are re-attested, not rewritten"
    );
}

// frob:tests crates/frob/src/refactor_rename.rs::RefactorRename
#[test]
fn a_changed_input_is_refused_as_a_stale_plan_and_writes_nothing() {
    let dir = fixture();
    let r = dir.path();
    let digest = plan_json(r, &[], "src/util.rs::helper", "assist")["plan_digest"]
        .as_str()
        .expect("digest")
        .to_owned();
    write(
        r,
        "src/util_test.rs",
        "// frob:tests src/util.rs::helper\n#[test]\nfn t() { /* edited */ }\n",
    );
    super::refactor_list::lease_everything(r);
    let before = tree(r);
    refused(
        r,
        &[
            "src/util.rs::helper",
            "assist",
            "--apply",
            "--plan-digest",
            &digest,
        ],
        3,
        "E-REFACTOR-PLAN-STALE",
    );
    assert_eq!(tree(r), before);
}

// frob:tests crates/frob/src/refactor_rename.rs::check_symbols
#[test]
fn a_missing_symbol_an_existing_name_and_a_file_target_are_refused_with_a_breadcrumb() {
    let dir = fixture();
    let r = dir.path();
    let before = tree(r);
    refused(r, &["src/util.rs::nope", "x"], 2, "E-RENAME-MISSING");
    refused(r, &["src/util.rs", "x"], 2, "E-REFACTOR-TARGET");
    refused(r, &["src/util.rs::helper", "a.b"], 2, "E-RENAME-NAME");
    refused(r, &["src/util.rs::helper", "helper"], 2, "E-RENAME-NAME");
    refused(
        r,
        &["src/util.rs::helper", "assist", "--source-done"],
        2,
        "E-RENAME-SOURCE",
    );
    assert_eq!(tree(r), before);
    write(
        r,
        "src/util.rs",
        &format!("{}pub fn assist() {{}}\n", read(r, "src/util.rs")),
    );
    refused(r, &["src/util.rs::helper", "assist"], 2, "E-RENAME-EXISTS");
}

// frob:tests crates/frob/src/refactor_rename.rs::settle_pins
#[test]
fn source_done_judges_pins_by_their_new_spelling_and_names_a_fake_baseline_key_manual() {
    let dir = fixture();
    let r = dir.path();
    let renamed = read(r, "src/util.rs").replace("helper", "assist");
    write(r, "src/util.rs", &renamed);
    let data = plan_json(
        r,
        &["--apply", "--source-done"],
        "src/util.rs::helper",
        "assist",
    );
    assert_eq!(data["applied"], true, "{data:#}");
    assert!(read(r, "src/util_test.rs").contains("frob:tests src/util.rs::assist"));
    assert!(
        steps(&data, "rekey")
            .iter()
            .any(|s| s["kind"] == "lock" && s["status"] == "done"),
        "the old lock row is carried to the renamed symbol: {data:#}"
    );
    assert!(
        steps(&data, "manual")
            .iter()
            .any(|s| s["kind"] == "baseline" && s["command"] == "frob baseline prune"),
        "{data:#}"
    );
}

// frob:tests crates/frob/src/refactor_rename.rs::rekey_baseline
#[test]
fn a_real_baseline_key_is_carried_to_the_new_name_with_source_done() {
    let dir = fixture();
    let r = dir.path();
    std::fs::remove_file(r.join("frob-baseline.toml")).expect("drop the fixture's fake key");
    write(r, "src/bare.rs", "pub fn bare() {}\n");
    common::commit_all(r);
    let made = ok(
        r,
        &[
            "ticket",
            "new",
            "--title",
            "debt",
            "--scope",
            "src/**",
            "--type",
            "chore",
            "--standalone",
            "--reason",
            "fixture",
        ],
    );
    let made: Value = serde_json::from_str(&made).expect("json");
    let id = made["data"]["id"].as_str().expect("ticket id").to_owned();
    ok(
        r,
        &[
            "baseline", "adopt", "DOC001", "--reason", "fixture", "--ticket", &id,
        ],
    );
    assert!(read(r, "frob-baseline.toml").contains("src/bare.rs::bare"));
    common::commit_all(r);
    write(r, "src/bare.rs", "pub fn plain() {}\n");
    let data = plan_json(
        r,
        &["--apply", "--source-done"],
        "src/bare.rs::bare",
        "plain",
    );
    let after = read(r, "frob-baseline.toml");
    assert!(
        after.contains("src/bare.rs::plain") && !after.contains("src/bare.rs::bare"),
        "{after}\n{data:#}"
    );
}

// frob:tests crates/frob/src/refactor_errors.rs::rename_doc
#[test]
fn explain_knows_every_rename_error_and_points_at_the_verb() {
    let dir = fixture();
    for code in [
        "E-RENAME-MISSING",
        "E-RENAME-EXISTS",
        "E-RENAME-NAME",
        "E-RENAME-SOURCE",
        "E-RENAME-AMBIGUOUS",
        "E-RENAME-QUALIFIED",
    ] {
        let (status, text) = frob(dir.path(), &["explain", code]);
        assert_eq!(status, 0, "{code}: {text}");
        assert!(text.contains("refactor rename"), "{code}: {text}");
    }
}

const SOURCE_UTIL: &str = "// frob:accept DOC001 fixture\n// frob:doc docs/guide.md#greeting\npub fn helper(x: u32) -> u32 {\n    x + 1\n}\n\npub fn twice(x: u32) -> u32 {\n    helper(helper(x))\n}\n\npub fn noted(x: u32) -> u32 {\n    helper(x) // helper(x) again\n}\n\npub fn words() -> &'static str {\n    \"helper(1)\"\n}\n";

// frob:ticket 01MAKA8XFT1P2AZ8DTBFRZVS3D
/// The fixture with call sites of `helper` in the same file.
fn source_fixture() -> tempfile::TempDir {
    let dir = fixture();
    write(dir.path(), "src/util.rs", SOURCE_UTIL);
    dir
}

// frob:tests crates/frob/src/refactor_source.rs::plan
#[test]
fn source_plan_lists_resolved_rewrites_and_manual_sites_and_writes_nothing() {
    let dir = source_fixture();
    let before = tree(dir.path());
    let data = plan_json(dir.path(), &["--source"], "src/util.rs::helper", "assist");
    assert_eq!(data["source"], true, "{data:#}");
    let src: Vec<(&str, u64)> = steps(&data, "rewrite")
        .iter()
        .filter(|s| s["kind"] == "source")
        .map(|s| {
            (
                s["file"].as_str().expect("file"),
                s["line"].as_u64().expect("line"),
            )
        })
        .collect();
    assert_eq!(
        src,
        vec![("src/util.rs", 3), ("src/util.rs", 8)],
        "{data:#}"
    );
    let manual: Vec<u64> = steps(&data, "manual")
        .iter()
        .filter(|s| s["kind"] == "call")
        .map(|s| s["line"].as_u64().expect("line"))
        .collect();
    assert_eq!(
        manual,
        vec![12],
        "the commented line is never guessed: {data:#}"
    );
    assert_eq!(tree(dir.path()), before, "a plan must not write");
}

// frob:tests crates/frob/src/refactor_rename.rs::RefactorRename
#[test]
fn source_apply_renames_the_definition_and_resolved_calls_only_and_keeps_the_pins_rule() {
    let dir = source_fixture();
    let r = dir.path();
    let plan = plan_json(r, &["--source"], "src/util.rs::helper", "assist");
    let digest = plan["plan_digest"].as_str().expect("digest").to_owned();
    let data = plan_json(
        r,
        &["--source", "--apply", "--plan-digest", &digest],
        "src/util.rs::helper",
        "assist",
    );
    assert_eq!(data["applied"], true, "{data:#}");
    let util = read(r, "src/util.rs");
    assert!(util.contains("pub fn assist(x: u32)"), "{util}");
    assert!(util.contains("    assist(assist(x))\n"), "{util}");
    assert!(
        util.contains("    helper(x) // helper(x) again\n"),
        "an uncertain line is left: {util}"
    );
    assert!(util.contains("\"helper(1)\""), "strings are left: {util}");
    assert!(read(r, "src/util_test.rs").contains("frob:tests src/util.rs::assist"));
    let next = ok(
        r,
        &[
            "refactor",
            "rename",
            "src/util.rs::helper",
            "assist",
            "--source-done",
        ],
    );
    assert!(next.contains("rename"), "{next}");
}

// frob:tests crates/frob/src/refactor_source.rs::plan
#[test]
fn source_stale_plans_and_unsupported_symbols_are_refused_with_breadcrumbs() {
    let dir = source_fixture();
    let r = dir.path();
    let digest = plan_json(r, &["--source"], "src/util.rs::helper", "assist")["plan_digest"]
        .as_str()
        .expect("digest")
        .to_owned();
    write(r, "src/util.rs", &format!("{SOURCE_UTIL}// edited\n"));
    super::refactor_list::lease_everything(r);
    let before = tree(r);
    refused(
        r,
        &[
            "src/util.rs::helper",
            "assist",
            "--source",
            "--apply",
            "--plan-digest",
            &digest,
        ],
        3,
        "E-REFACTOR-PLAN-STALE",
    );
    assert_eq!(tree(r), before, "a stale plan writes nothing");
    write(r, "src/types.rs", "pub struct Thing;\n");
    refused(
        r,
        &["src/types.rs::Thing", "Other", "--source"],
        2,
        "E-RENAME-SOURCE-UNSUPPORTED",
    );
    refused(
        r,
        &["src/util.rs::helper", "assist", "--source", "--source-done"],
        2,
        "--source",
    );
}

// frob:tests crates/frob/src/refactor_lease.rs::require_lease
#[test]
fn source_apply_needs_a_lease_covering_every_edited_file() {
    let dir = source_fixture();
    let (code, text) = super::refactor_list::frob_raw(
        dir.path(),
        &[
            "refactor",
            "rename",
            "src/util.rs::helper",
            "assist",
            "--source",
            "--apply",
        ],
    );
    assert_ne!(code, 0, "{text}");
    assert!(
        text.contains("E-REFACTOR-NOT-LEASED") || text.contains("lease"),
        "{text}"
    );
    assert!(read(dir.path(), "src/util.rs").contains("pub fn helper"));
}

// frob:ticket 01MAKA8YF4ZV0PB5DGKTT49G9Z
/// Add a copy of the fixture's file approval keyed by the symref `SUBJECT_SYMREF` (what an accept at that symbol approves).
fn add_symbol_approval(r: &Path, symref: &str) -> String {
    let lock = read(r, "frob.lock");
    let start = lock.find("[[approval]]").expect("fixture approval");
    let block = &lock[start..];
    let end = block[1..].find("[[").map_or(block.len(), |i| i + 1);
    let copy = block[..end].replace(
        "accept:src/util.rs:DOC001",
        &format!("accept:{symref}:DOC001"),
    );
    write(r, "frob.lock", &format!("{lock}\n{copy}"));
    copy
}

/// The approval blocks of a lock text, each without its subject line.
fn approval_bodies(lock: &str) -> Vec<String> {
    lock.split("[[approval]]")
        .skip(1)
        .map(|b| b.lines().filter(|l| !l.starts_with("subject")).collect())
        .collect()
}

// frob:tests crates/frob/src/refactor_accept_rekey.rs::commit
// frob:ticket 01MAKA8YF4ZV0PB5DGKTT49G9Z
#[test]
fn source_apply_rekeys_an_approval_of_the_renamed_symbol_and_keeps_every_other_field() {
    let dir = source_fixture();
    let r = dir.path();
    add_symbol_approval(r, "src/util.rs::helper");
    let before = read(r, "frob.lock");
    let plan = plan_json(r, &["--source"], "src/util.rs::helper", "assist");
    let planned: Vec<&Value> = steps(&plan, "rekey")
        .into_iter()
        .filter(|s| s["kind"] == "approval")
        .collect();
    assert_eq!(planned.len(), 1, "{plan:#}");
    assert_eq!(read(r, "frob.lock"), before, "a plan must not write");
    let digest = plan["plan_digest"].as_str().expect("digest").to_owned();
    let data = plan_json(
        r,
        &["--source", "--apply", "--plan-digest", &digest],
        "src/util.rs::helper",
        "assist",
    );
    assert_eq!(data["applied"], true, "{data:#}");
    let after = read(r, "frob.lock");
    assert!(
        after.contains("accept:src/util.rs::assist:DOC001"),
        "{after}"
    );
    assert!(
        !after.contains("accept:src/util.rs::helper:DOC001"),
        "{after}"
    );
    let mut want = approval_bodies(&before);
    let mut got = approval_bodies(&after);
    want.sort();
    got.sort();
    assert_eq!(got, want, "only the subject changes");
    assert!(
        steps(&data, "reapprove")
            .iter()
            .any(|s| s["kind"] == "approval"
                && s["note"]
                    .as_str()
                    .is_some_and(|n| n.contains("file fingerprint"))),
        "the edited file's own approval is a reapprove step: {data:#}"
    );
}

// frob:tests crates/frob/src/refactor_accept_rekey.rs::verify
// frob:ticket 01MAKA8YF4ZV0PB5DGKTT49G9Z
#[test]
fn an_approval_whose_digest_would_change_is_refused_and_becomes_a_reapprove_step() {
    let dir = fixture();
    let r = dir.path();
    write(
        r,
        "src/util.rs",
        "pub fn fact(n: u32) -> u32 {\n    if n == 0 { 1 } else { n * fact(n - 1) }\n}\n",
    );
    common::commit_all(r);
    ok(r, &["ack", "src/util.rs::fact", "--reason", "fixture"]);
    add_symbol_approval(r, "src/util.rs::fact");
    let before = read(r, "frob.lock");
    let data = plan_json(
        r,
        &["--source", "--apply"],
        "src/util.rs::fact",
        "factorial",
    );
    assert_eq!(data["applied"], true, "{data:#}");
    assert!(read(r, "src/util.rs").contains("n * factorial(n - 1)"));
    let after = read(r, "frob.lock");
    assert_eq!(after, before, "a refused rekey writes nothing: {after}");
    assert!(
        steps(&data, "reapprove")
            .iter()
            .any(|s| s["kind"] == "approval"
                && s["command"] == "frob approve accept:src/util.rs::factorial:DOC001"),
        "{data:#}"
    );
}

// frob:tests crates/frob/src/refactor_accept_rekey.rs::steps
// frob:ticket 01MAKA8YF4ZV0PB5DGKTT49G9Z
#[test]
fn without_source_the_approval_rekey_is_deferred_and_apply_leaves_the_lock_alone() {
    let dir = fixture();
    let r = dir.path();
    add_symbol_approval(r, "src/util.rs::helper");
    let before = read(r, "frob.lock");
    let data = plan_json(r, &["--apply"], "src/util.rs::helper", "assist");
    assert!(
        steps(&data, "rekey").iter().any(|s| s["kind"] == "approval"
            && s["status"] == "deferred"
            && s["command"]
                .as_str()
                .is_some_and(|c| c.contains("--source-done"))),
        "{data:#}"
    );
    assert_eq!(read(r, "frob.lock"), before);
}

// frob:ticket 01MAKA8Z01HSP32JCKCXQ7T7YH
const TRAIT_IMPLS: &str = "pub struct W;\n\npub trait Tr {\n    fn go(&self);\n}\n\npub trait Ur {\n    fn go(&self);\n}\n\nimpl Tr for W {\n    fn go(&self) {}\n}\n\nimpl Ur for W {\n    fn go(&self) {}\n}\n\nimpl Default for W {\n    fn default() -> Self {\n        W\n    }\n}\n";

// frob:ticket 01MAKA8Z01HSP32JCKCXQ7T7YH
/// The fixture whose `W` has two trait impls sharing a method name (spelled `W[Tr].go` and `W[Ur].go`) and pins naming both spellings.
fn trait_fixture() -> tempfile::TempDir {
    let dir = fixture();
    let r = dir.path();
    write(r, "src/util.rs", TRAIT_IMPLS);
    write(
        r,
        "src/util_test.rs",
        "// frob:tests src/util.rs::W[Tr].go\n#[test]\nfn a() {}\n// frob:tests src/util.rs::W[Ur].go\n#[test]\nfn b() {}\n",
    );
    dir
}

// frob:tests crates/frob/src/refactor_rename.rs::qualified_renamed
#[test]
fn a_trait_impl_member_is_renamed_by_its_pins_to_the_plain_spelling_and_the_trait_stays_manual() {
    let dir = trait_fixture();
    let r = dir.path();
    let before = tree(r);
    let data = plan_json(r, &[], "src/util.rs::W[Tr].go", "run");
    assert_eq!(data["new_symbol"], "src/util.rs::W.run", "{data:#}");
    assert!(
        steps(&data, "manual").iter().any(|s| s["kind"] == "trait"),
        "{data:#}"
    );
    assert_eq!(tree(r), before, "a plan must not write");
    let digest = data["plan_digest"].as_str().expect("digest").to_owned();
    let data = plan_json(
        r,
        &["--apply", "--plan-digest", &digest],
        "src/util.rs::W[Tr].go",
        "run",
    );
    assert_eq!(data["applied"], true, "{data:#}");
    let t = read(r, "src/util_test.rs");
    assert!(t.contains("frob:tests src/util.rs::W.run\n"), "{t}");
    assert!(t.contains("frob:tests src/util.rs::W[Ur].go\n"), "{t}");
    assert_eq!(
        read(r, "src/util.rs"),
        TRAIT_IMPLS,
        "the editor renames code"
    );
}

// frob:tests crates/frob/src/refactor_rename.rs::qualified_renamed
#[test]
fn source_done_takes_the_spelling_that_resolves_after_the_editor_renamed_the_method() {
    let dir = trait_fixture();
    let r = dir.path();
    // `Tr::go` renamed: the trait and its impl say `run`, so `W.run` is plain and `W[Ur].go` becomes `W.go`
    write(
        r,
        "src/util.rs",
        &TRAIT_IMPLS
            .replacen("fn go(&self);", "fn run(&self);", 1)
            .replacen(
                "impl Tr for W {\n    fn go",
                "impl Tr for W {\n    fn run",
                1,
            ),
    );
    let data = plan_json(r, &["--source-done"], "src/util.rs::W[Tr].go", "run");
    assert_eq!(data["new_symbol"], "src/util.rs::W.run", "{data:#}");
    assert!(
        steps(&data, "rewrite")
            .iter()
            .any(|s| s["file"] == "src/util_test.rs"),
        "{data:#}"
    );
}

// frob:tests crates/frob/src/refactor_rename.rs::qualified_renamed
#[test]
fn impl_blocks_copies_collisions_and_source_of_trait_members_are_refused_with_a_breadcrumb() {
    let dir = trait_fixture();
    let r = dir.path();
    let before = tree(r);
    refused(r, &["src/util.rs::W[Tr]", "x"], 2, "E-RENAME-QUALIFIED");
    refused(
        r,
        &["src/util.rs::W[Tr].go[dup2]", "x"],
        2,
        "E-RENAME-QUALIFIED",
    );
    refused(r, &["src/util.rs::W[Zed].go", "x"], 2, "E-RENAME-MISSING");
    refused(r, &["src/util.rs::W[Tr].go", "a.b"], 2, "E-RENAME-NAME");
    // `W.default` is a sibling member of the type: renaming into it would respell both
    refused(
        r,
        &["src/util.rs::W[Tr].go", "default"],
        2,
        "E-RENAME-QUALIFIED",
    );
    refused(
        r,
        &["src/util.rs::W[Tr].go", "run", "--source"],
        2,
        "E-RENAME-SOURCE-UNSUPPORTED",
    );
    assert_eq!(tree(r), before);
}

// frob:tests crates/frob/src/refactor_symbol_lock.rs::commit
// frob:ticket 01MAMF8M29C4YJZQ61KTMJKXNE
#[test]
fn source_done_carries_the_lock_row_of_a_renamed_symbol_with_a_recomputed_sig() {
    let dir = fixture();
    let r = dir.path();
    let before = read(r, "frob.lock");
    assert!(
        before.contains("symref = \"src/util.rs::helper\""),
        "{before}"
    );
    let util = read(r, "src/util.rs");
    write(
        r,
        "src/util.rs",
        &util.replace("pub fn helper", "pub fn assist"),
    );
    let plan = plan_json(r, &["--source-done"], "src/util.rs::helper", "assist");
    assert!(
        steps(&plan, "rekey")
            .iter()
            .any(|s| s["kind"] == "lock" && s["status"] == "planned"),
        "{plan:#}"
    );
    assert_eq!(read(r, "frob.lock"), before, "the plan writes nothing");
    let data = plan_json(
        r,
        &["--apply", "--source-done"],
        "src/util.rs::helper",
        "assist",
    );
    assert_eq!(data["applied"], true, "{data:#}");
    let after = read(r, "frob.lock");
    assert!(
        after.contains("symref = \"src/util.rs::assist\""),
        "{after}"
    );
    assert!(
        !after.contains("symref = \"src/util.rs::helper\""),
        "{after}"
    );
    assert!(after.contains("rename"), "the ack log records it: {after}");
    let sig = |t: &str, k: &str| {
        let at = t.find(&format!("symref = \"{k}\"")).expect("row");
        let row = &t[at..];
        let line = row.lines().find(|l| l.starts_with("sig =")).expect("sig");
        line.to_owned()
    };
    assert_ne!(
        sig(&before, "src/util.rs::helper"),
        sig(&after, "src/util.rs::assist"),
        "sig is recomputed under the new name"
    );
    assert!(
        steps(&data, "rekey")
            .iter()
            .any(|s| s["kind"] == "lock" && s["status"] == "done"),
        "{data:#}"
    );
}

// frob:tests crates/frob/src/refactor_symbol_lock.rs::verify
// frob:ticket 01MAMF8M29C4YJZQ61KTMJKXNE
#[test]
fn a_renamed_symbol_whose_body_changed_keeps_its_old_row_and_says_reack() {
    let dir = fixture();
    let r = dir.path();
    let before = read(r, "frob.lock");
    write(
        r,
        "src/util.rs",
        &read(r, "src/util.rs")
            .replace("pub fn helper", "pub fn assist")
            .replace("x + 1", "x + 5"),
    );
    let data = plan_json(
        r,
        &["--apply", "--source-done"],
        "src/util.rs::helper",
        "assist",
    );
    assert!(
        steps(&data, "reapprove").iter().any(|s| s["kind"] == "lock"
            && s["command"]
                .as_str()
                .is_some_and(|c| c.starts_with("frob ack src/util.rs::assist"))),
        "{data:#}"
    );
    assert_eq!(read(r, "frob.lock"), before, "the lock is left as it was");
}
