//! `frob refactor move SYMREF TO_FILE`: the plan leaves the tree alone, `--apply` rewrites the `frob:tests` and
//! accept-at pins, lock rows are `reapprove`, owner and Cargo changes are `manual`, `--source-done` judges pins by the
//! new spelling, and every mismatch is a refusal with a breadcrumb (docs/design/shared/refactoring.md, slice R5).
// frob:ticket 01MAJWJH9NY23V3F13HVAKG1VN

use std::path::Path;

use serde_json::Value;

use super::refactor_list::{fixture, frob, ok, write};

fn read(root: &Path, rel: &str) -> String {
    std::fs::read_to_string(root.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

fn plan_json(dir: &Path, extra: &[&str], from: &str, to: &str) -> Value {
    let mut args = vec!["--json", "refactor", "move", from, to];
    args.extend_from_slice(extra);
    serde_json::from_str::<Value>(&ok(dir, &args)).expect("json")["data"].clone()
}

fn steps<'a>(data: &'a Value, class: &str) -> Vec<&'a Value> {
    data["steps"]
        .as_array()
        .expect("steps")
        .iter()
        .filter(|s| s["class"] == class)
        .collect()
}

fn refused(dir: &Path, args: &[&str], want: &str) {
    refused_with(dir, args, want, 2);
}

fn refused_with(dir: &Path, args: &[&str], want: &str, code: i32) {
    let mut a = vec!["refactor", "move"];
    a.extend_from_slice(args);
    let (got, text) = frob(dir, &a);
    assert_eq!(got, code, "{args:?}: {text}");
    assert!(text.contains(want), "{args:?} wants {want}: {text}");
    assert!(text.contains("frob refactor"), "breadcrumb missing: {text}");
}

// frob:tests crates/frob/src/refactor_move_symbol.rs::run
#[test]
fn the_plan_lists_rewrites_reapprove_and_manual_steps_and_writes_nothing() {
    let dir = fixture();
    let r = dir.path();
    let (util, test, model) = (
        read(r, "src/util.rs"),
        read(r, "src/util_test.rs"),
        read(r, "design/model.grmb"),
    );
    write(r, "other/Cargo.toml", "[package]\nname = \"other\"\n");
    let data = plan_json(r, &[], "src/util.rs::helper", "other/lib.rs");
    assert_eq!(data["kind"], "symbol", "{data:#}");
    assert_eq!(data["to"], "other/lib.rs::helper", "{data:#}");
    assert_eq!(data["applied"], false, "{data:#}");
    let files: Vec<&str> = steps(&data, "rewrite")
        .iter()
        .map(|s| s["file"].as_str().expect("file"))
        .collect();
    assert!(files.contains(&"src/util_test.rs"), "{files:?}");
    assert!(files.contains(&"design/model.grmb"), "{files:?}");
    assert!(
        steps(&data, "reapprove")
            .iter()
            .any(|s| s["kind"] == "lock"),
        "{data:#}"
    );
    let manual: Vec<&str> = steps(&data, "manual")
        .iter()
        .filter_map(|s| s["kind"].as_str())
        .collect();
    assert!(
        manual.contains(&"capability") && manual.contains(&"cargo"),
        "{manual:?}"
    );
    assert_eq!(read(r, "src/util.rs"), util);
    assert_eq!(read(r, "src/util_test.rs"), test);
    assert_eq!(read(r, "design/model.grmb"), model);
}

// frob:tests crates/frob/src/refactor_move_symbol.rs::apply
#[test]
fn apply_rewrites_pins_never_the_lock_or_the_source_and_a_stale_digest_is_refused() {
    let dir = fixture();
    let r = dir.path();
    let lock = read(r, "frob.lock");
    let util = read(r, "src/util.rs");
    refused_with(
        r,
        &[
            "src/util.rs::helper",
            "src/dest.rs",
            "--plan-digest",
            "nope",
        ],
        "E-REFACTOR-PLAN-STALE",
        3,
    );
    assert_eq!(
        read(r, "src/util_test.rs")
            .matches("util.rs::helper")
            .count(),
        1
    );
    let data = plan_json(r, &["--apply"], "src/util.rs::helper", "src/dest.rs");
    assert_eq!(data["applied"], true, "{data:#}");
    assert!(read(r, "src/util_test.rs").contains("frob:tests src/dest.rs::helper"));
    let model = read(r, "design/model.grmb");
    assert!(model.contains("at \"src/dest.rs::helper\""), "{model}");
    assert!(model.contains("may env.read at \"src/util.rs\""), "{model}");
    assert_eq!(read(r, "frob.lock"), lock);
    assert_eq!(read(r, "src/util.rs"), util, "the editor moves code");
}

// frob:tests crates/frob/src/refactor_move_symbol.rs::check_symbols
#[test]
fn bad_symbols_and_destinations_are_refused_with_a_breadcrumb() {
    let dir = fixture();
    let r = dir.path();
    refused(
        r,
        &["src/util.rs::nope", "src/dest.rs"],
        "E-MOVE-SYMBOL-MISSING",
    );
    refused(
        r,
        &["src/util.rs::helper", "src/util.rs"],
        "E-MOVE-SYMBOL-TARGET",
    );
    refused(r, &["src/util.rs::helper", "src/"], "E-MOVE-SYMBOL-TARGET");
    refused(
        r,
        &["src/util.rs::helper", "src/dest.rs", "--source-done"],
        "E-MOVE-SYMBOL-SOURCE",
    );
    refused(
        r,
        &["src/util.rs", "src/dest.rs", "--source-done"],
        "E-REFACTOR-TARGET",
    );
    write(r, "src/dest.rs", "pub fn helper() {}\n");
    refused(
        r,
        &["src/util.rs::helper", "src/dest.rs"],
        "E-MOVE-SYMBOL-EXISTS",
    );
}

// frob:tests crates/frob/src/refactor_move_symbol.rs::run
#[test]
fn source_done_judges_pins_by_the_new_file() {
    let dir = fixture();
    let r = dir.path();
    write(
        r,
        "src/dest.rs",
        "pub fn helper(x: u32) -> u32 {\n    x + 3\n}\n",
    );
    write(
        r,
        "src/util.rs",
        "// frob:doc docs/guide.md#greeting\npub fn other() {}\n",
    );
    let data = plan_json(
        r,
        &["--apply", "--source-done"],
        "src/util.rs::helper",
        "src/dest.rs",
    );
    assert_eq!(data["applied"], true, "{data:#}");
    assert!(read(r, "src/util_test.rs").contains("frob:tests src/dest.rs::helper"));
    assert!(
        steps(&data, "reapprove")
            .iter()
            .any(|s| s["kind"] == "lock"),
        "{data:#}"
    );
}

// frob:tests crates/frob/src/refactor_errors.rs::MOVE_SYMBOL_TARGET
#[test]
fn explain_knows_every_symbol_move_error_and_points_at_the_verb() {
    let dir = fixture();
    for code in [
        "E-MOVE-SYMBOL-TARGET",
        "E-MOVE-SYMBOL-MISSING",
        "E-MOVE-SYMBOL-EXISTS",
        "E-MOVE-SYMBOL-SOURCE",
        "E-MOVE-SYMBOL-AMBIGUOUS",
        "E-MOVE-SYMBOL-QUALIFIED",
        "E-MOVE-SYMBOL-MEMBER",
    ] {
        let (status, text) = frob(dir.path(), &["explain", code]);
        assert_eq!(status, 0, "{code}: {text}");
        assert!(text.contains("refactor move"), "{code}: {text}");
    }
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

// frob:tests crates/frob/src/refactor_accept_rekey.rs::collect
// frob:ticket 01MAKA8YF4ZV0PB5DGKTT49G9Z
#[test]
fn source_done_rekeys_an_approval_of_the_moved_symbol_and_keeps_every_other_field() {
    let dir = fixture();
    let r = dir.path();
    add_symbol_approval(r, "src/util.rs::helper");
    let before = read(r, "frob.lock");
    write(
        r,
        "src/dest.rs",
        "// frob:accept DOC001 fixture\n// frob:doc docs/guide.md#greeting\npub fn helper(x: u32) -> u32 {\n    x + 1\n}\n",
    );
    write(r, "src/util.rs", "pub fn other() {}\n");
    let data = plan_json(
        r,
        &["--apply", "--source-done"],
        "src/util.rs::helper",
        "src/dest.rs",
    );
    assert_eq!(data["applied"], true, "{data:#}");
    let after = read(r, "frob.lock");
    assert!(
        after.contains("accept:src/dest.rs::helper:DOC001"),
        "{after}"
    );
    assert!(
        !after.contains("accept:src/util.rs::helper:DOC001"),
        "{after}"
    );
    let (mut want, mut got) = (approval_bodies(&before), approval_bodies(&after));
    want.sort();
    got.sort();
    assert_eq!(got, want, "only the subject changes");
}

// frob:tests crates/frob/src/refactor_accept_rekey.rs::verify
// frob:ticket 01MAKA8YF4ZV0PB5DGKTT49G9Z
#[test]
fn a_moved_symbol_whose_digest_changed_keeps_its_old_approval_row_and_says_reapprove() {
    let dir = fixture();
    let r = dir.path();
    add_symbol_approval(r, "src/util.rs::helper");
    let before = read(r, "frob.lock");
    write(
        r,
        "src/dest.rs",
        "pub fn helper(x: u32) -> u32 {\n    x + 2\n}\n",
    );
    write(r, "src/util.rs", "pub fn other() {}\n");
    let data = plan_json(
        r,
        &["--apply", "--source-done"],
        "src/util.rs::helper",
        "src/dest.rs",
    );
    assert_eq!(read(r, "frob.lock"), before, "{data:#}");
    assert!(
        steps(&data, "reapprove")
            .iter()
            .any(|s| s["kind"] == "approval"
                && s["command"] == "frob approve accept:src/dest.rs::helper:DOC001"),
        "{data:#}"
    );
}

// frob:tests crates/frob/src/refactor_symbol_lock.rs::commit
// frob:ticket 01MAKF7T90GM2NM0EHC2NCBBZ7
#[test]
fn source_done_rekeys_the_lock_row_of_a_moved_symbol_and_logs_the_rename() {
    let dir = fixture();
    let r = dir.path();
    let before = read(r, "frob.lock");
    assert!(
        before.contains("symref = \"src/util.rs::helper\""),
        "{before}"
    );
    let util = read(r, "src/util.rs");
    let at = util.find("pub fn helper").expect("helper");
    let body = &util[at..];
    let end = body.find("\n}\n").map_or(body.len(), |i| i + 3);
    write(r, "src/dest.rs", &format!("{}\n", &body[..end]));
    write(
        r,
        "src/util.rs",
        &format!("{}{}", &util[..at], &body[end..]),
    );
    let plan = plan_json(r, &["--source-done"], "src/util.rs::helper", "src/dest.rs");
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
        "src/dest.rs",
    );
    assert_eq!(data["applied"], true, "{data:#}");
    let after = read(r, "frob.lock");
    assert!(after.contains("src/dest.rs::helper"), "{after}");
    assert!(
        !after.contains("symref = \"src/util.rs::helper\""),
        "{after}"
    );
    assert!(after.contains("rename"), "the ack log records it: {after}");
    assert!(
        steps(&data, "rekey")
            .iter()
            .any(|s| s["kind"] == "lock" && s["status"] == "done"),
        "{data:#}"
    );
}

// frob:tests crates/frob/src/refactor_symbol_lock.rs::verify
// frob:ticket 01MAKF7T90GM2NM0EHC2NCBBZ7
#[test]
fn a_lock_row_whose_digest_changed_is_left_and_says_reack() {
    let dir = fixture();
    let r = dir.path();
    let before = read(r, "frob.lock");
    write(
        r,
        "src/dest.rs",
        "pub fn helper(x: u32) -> u32 {\n    x + 2\n}\n",
    );
    write(r, "src/util.rs", "pub fn other() {}\n");
    let data = plan_json(
        r,
        &["--apply", "--source-done"],
        "src/util.rs::helper",
        "src/dest.rs",
    );
    assert!(
        steps(&data, "reapprove").iter().any(|s| s["kind"] == "lock"
            && s["command"]
                .as_str()
                .is_some_and(|c| c.starts_with("frob ack src/dest.rs::helper"))),
        "{data:#}"
    );
    assert!(read(r, "frob.lock").contains("symref = \"src/util.rs::helper\""));
    assert!(before.contains("symref = \"src/util.rs::helper\""));
}

// frob:ticket 01MAKF7SQZ942CJ6HB7281TSBF
const MEMBERS: &str = "pub struct Widget;\n\nimpl Widget {\n    pub fn new() -> Self {\n        Widget\n    }\n    pub fn size(&self) -> u32 {\n        1\n    }\n}\n\npub trait Shape {\n    fn area(&self) -> u32;\n}\n\npub fn other() {}\n\npub fn third() {}\n";

// frob:ticket 01MAKF7SQZ942CJ6HB7281TSBF
/// The fixture with a type, its inherent methods, a trait and free functions in `src/util.rs`, each named by a `frob:tests` pin.
fn members_fixture() -> tempfile::TempDir {
    let dir = fixture();
    let r = dir.path();
    write(r, "src/util.rs", MEMBERS);
    write(
        r,
        "src/util_test.rs",
        "// frob:tests src/util.rs::Widget.new\n#[test]\nfn a() {}\n// frob:tests src/util.rs::other\n#[test]\nfn b() {}\n// frob:tests src/util.rs::third\n#[test]\nfn c() {}\n",
    );
    dir
}

// frob:tests crates/frob/src/refactor_move_symbol.rs::moved_symref
#[test]
fn an_inherent_method_moves_with_its_type_name_and_its_pin_is_rewritten() {
    let dir = members_fixture();
    let r = dir.path();
    let data = plan_json(r, &[], "src/util.rs::Widget.new", "src/dest.rs");
    assert_eq!(data["to"], "src/dest.rs::Widget.new", "{data:#}");
    assert_eq!(
        data["moves"][0]["from"], "src/util.rs::Widget.new",
        "{data:#}"
    );
    let util = read(r, "src/util.rs");
    let data = plan_json(r, &["--apply"], "src/util.rs::Widget.new", "src/dest.rs");
    assert_eq!(data["applied"], true, "{data:#}");
    let t = read(r, "src/util_test.rs");
    assert!(t.contains("frob:tests src/dest.rs::Widget.new\n"), "{t}");
    assert!(t.contains("frob:tests src/util.rs::other\n"), "{t}");
    assert_eq!(read(r, "src/util.rs"), util, "the editor moves code");
}

// frob:tests crates/frob/src/refactor_move_symbol.rs::run
#[test]
fn several_symbols_are_one_plan_one_digest_and_one_write() {
    let dir = members_fixture();
    let r = dir.path();
    let args = [
        "src/util.rs::Widget.new",
        "src/util.rs::other",
        "src/util.rs::third",
    ];
    let one = |extra: &[&str]| {
        let mut a = vec!["--json", "refactor", "move"];
        a.extend_from_slice(&args);
        a.push("src/dest.rs");
        a.extend_from_slice(extra);
        serde_json::from_str::<Value>(&ok(r, &a)).expect("json")
    };
    let before = read(r, "src/util_test.rs");
    let plan = one(&[]);
    let data = &plan["data"];
    assert_eq!(
        data["moves"].as_array().expect("moves").len(),
        3,
        "{data:#}"
    );
    assert_eq!(
        steps(data, "rewrite").len(),
        3,
        "one rewrite per pin of the three symbols: {data:#}"
    );
    let mut text_args = vec!["refactor", "move"];
    text_args.extend_from_slice(&args);
    text_args.push("src/dest.rs");
    let next = ok(r, &text_args);
    assert!(
        args.iter().all(|a| next.contains(a)) && next.contains("src/dest.rs"),
        "{next}"
    );
    assert_eq!(read(r, "src/util_test.rs"), before);
    let digest = data["plan_digest"].as_str().expect("digest").to_owned();
    let applied = one(&["--apply", "--plan-digest", &digest]);
    assert_eq!(applied["data"]["applied"], true, "{applied:#}");
    let t = read(r, "src/util_test.rs");
    for want in ["Widget.new", "other", "third"] {
        assert!(
            t.contains(&format!("frob:tests src/dest.rs::{want}\n")),
            "{t}"
        );
    }
    assert!(!t.contains("src/util.rs::"), "{t}");
}

// frob:tests crates/frob/src/refactor_move_symbol.rs::run
#[test]
fn a_multi_symbol_plan_with_one_bad_symbol_writes_nothing() {
    let dir = members_fixture();
    let r = dir.path();
    let before = read(r, "src/util_test.rs");
    refused(
        r,
        &[
            "src/util.rs::other",
            "src/util.rs::nope",
            "src/dest.rs",
            "--apply",
        ],
        "E-MOVE-SYMBOL-MISSING",
    );
    assert_eq!(read(r, "src/util_test.rs"), before);
    refused_with(
        r,
        &[
            "src/util.rs::other",
            "src/util.rs::third",
            "src/dest.rs",
            "--plan-digest",
            "nope",
        ],
        "E-REFACTOR-PLAN-STALE",
        3,
    );
}

// frob:tests crates/frob/src/refactor_move_symbol.rs::check_member
#[test]
fn members_the_index_cannot_prove_inherent_and_overlapping_sources_are_refused() {
    let dir = members_fixture();
    let r = dir.path();
    refused(
        r,
        &["src/util.rs::Shape.area", "src/dest.rs"],
        "E-MOVE-SYMBOL-MEMBER",
    );
    refused(
        r,
        &[
            "src/util.rs::impl[Default for Widget].default",
            "src/dest.rs",
        ],
        "E-MOVE-SYMBOL-QUALIFIED",
    );
    refused(
        r,
        &["src/util.rs::other", "src/util.rs::other", "src/dest.rs"],
        "E-MOVE-SYMBOL-TARGET",
    );
    refused(
        r,
        &[
            "src/util.rs::Widget",
            "src/util.rs::Widget.new",
            "src/dest.rs",
        ],
        "E-MOVE-SYMBOL-TARGET",
    );
    refused(
        r,
        &["src/util.rs::other", "src/util.rs", "src/dest.rs"],
        "E-REFACTOR-TARGET",
    );
    refused(
        r,
        &["src/util.rs", "src/util_test.rs", "src/dest.rs"],
        "E-REFACTOR-TARGET",
    );
}

// frob:tests crates/frob/src/refactor_move_symbol.rs::run
#[test]
fn apply_needs_a_lease_that_covers_every_written_file() {
    let dir = members_fixture();
    let r = dir.path();
    let (code, text) = super::refactor_list::frob_raw(
        r,
        &[
            "refactor",
            "move",
            "src/util.rs::other",
            "src/dest.rs",
            "--apply",
        ],
    );
    assert_ne!(code, 0, "{text}");
    assert!(text.contains("E-REFACTOR-NOT-LEASED"), "{text}");
    assert!(read(r, "src/util_test.rs").contains("src/util.rs::other"));
}

// frob:ticket 01MAKA8Z01HSP32JCKCXQ7T7YH
const BLOCKS: &str = "pub struct W;\n\npub trait Tr {\n    fn go(&self);\n}\n\npub trait Ur {\n    fn go(&self);\n}\n\nimpl Tr for W {\n    fn go(&self) {}\n}\n\nimpl Ur for W {\n    fn go(&self) {}\n}\n\nimpl Default for W {\n    fn default() -> Self {\n        W\n    }\n}\n\nimpl W {\n    pub fn new() -> Self {\n        W\n    }\n}\n\nimpl W {\n    pub fn size(&self) -> u32 {\n        1\n    }\n}\n";

// frob:ticket 01MAKA8Z01HSP32JCKCXQ7T7YH
/// The fixture with trait impls (two sharing a method name, so those members are spelled `W[Tr].go`), a plain trait impl and two inherent impls of one type.
fn blocks_fixture() -> tempfile::TempDir {
    let dir = fixture();
    let r = dir.path();
    write(r, "src/util.rs", BLOCKS);
    write(
        r,
        "src/util_test.rs",
        "// frob:tests src/util.rs::W[Tr].go\n#[test]\nfn a() {}\n// frob:tests src/util.rs::W.default\n#[test]\nfn b() {}\n// frob:tests src/util.rs::W[Default]\n#[test]\nfn c() {}\n",
    );
    dir
}

// frob:tests crates/frob/src/refactor_move_symbol.rs::impl_block_moves
#[test]
fn a_trait_impl_block_moves_with_its_members_and_every_pin_follows_in_one_plan() {
    let dir = blocks_fixture();
    let r = dir.path();
    let util = read(r, "src/util.rs");
    let data = plan_json(r, &[], "src/util.rs::W[Default]", "src/dest.rs");
    assert_eq!(
        data["to"], "src/dest.rs::W[Default], src/dest.rs::W.default",
        "{data:#}"
    );
    assert_eq!(data["moves"].as_array().map(Vec::len), Some(2), "{data:#}");
    let digest = data["plan_digest"].as_str().expect("digest").to_owned();
    let data = plan_json(
        r,
        &["--apply", "--plan-digest", &digest],
        "src/util.rs::W[Default]",
        "src/dest.rs",
    );
    assert_eq!(data["applied"], true, "{data:#}");
    let t = read(r, "src/util_test.rs");
    assert!(t.contains("frob:tests src/dest.rs::W.default\n"), "{t}");
    assert!(t.contains("frob:tests src/dest.rs::W[Default]\n"), "{t}");
    assert!(t.contains("frob:tests src/util.rs::W[Tr].go\n"), "{t}");
    assert_eq!(read(r, "src/util.rs"), util, "the editor moves code");
}

// frob:tests crates/frob/src/refactor_move_symbol.rs::impl_block_moves
#[test]
fn an_inherent_impl_block_without_a_twin_moves_with_its_methods() {
    let dir = blocks_fixture();
    let r = dir.path();
    write(
        r,
        "src/util.rs",
        &BLOCKS.replace(
            "impl W {\n    pub fn size(&self) -> u32 {\n        1\n    }\n}\n",
            "",
        ),
    );
    let data = plan_json(r, &[], "src/util.rs::W[impl]", "src/dest.rs");
    assert_eq!(
        data["to"], "src/dest.rs::W[impl], src/dest.rs::W.new",
        "{data:#}"
    );
}

// frob:tests crates/frob/src/refactor_move_symbol.rs::impl_block_moves
#[test]
fn qualified_members_copies_twins_and_lone_trait_members_are_refused_with_a_breadcrumb() {
    let dir = blocks_fixture();
    let r = dir.path();
    let before = read(r, "src/util_test.rs");
    // the members of these two blocks are spelled `W[Tr].go` and `W[Ur].go`, so moving one respells the other
    refused(
        r,
        &["src/util.rs::W[Tr]", "src/dest.rs"],
        "E-MOVE-SYMBOL-QUALIFIED",
    );
    refused(
        r,
        &["src/util.rs::W[Ur]", "src/dest.rs"],
        "E-MOVE-SYMBOL-QUALIFIED",
    );
    // a member of a trait impl cannot leave its block
    refused(
        r,
        &["src/util.rs::W[Tr].go", "src/dest.rs"],
        "E-MOVE-SYMBOL-QUALIFIED",
    );
    // two inherent impls of one type: the first has a twin, the second is a numbered copy
    refused(
        r,
        &["src/util.rs::W[impl]", "src/dest.rs"],
        "E-MOVE-SYMBOL-QUALIFIED",
    );
    refused(
        r,
        &["src/util.rs::W[impl][dup2]", "src/dest.rs"],
        "E-MOVE-SYMBOL-QUALIFIED",
    );
    // a block that does not exist and a bracketed name that is not an impl
    refused(
        r,
        &["src/util.rs::W[Nope]", "src/dest.rs"],
        "E-MOVE-SYMBOL-MISSING",
    );
    assert_eq!(read(r, "src/util_test.rs"), before);
}

// frob:tests crates/frob/src/refactor_move_symbol.rs::impl_block_moves
#[test]
fn a_block_already_in_the_destination_and_a_destination_sibling_member_are_refused() {
    let dir = blocks_fixture();
    let r = dir.path();
    write(
        r,
        "src/dest.rs",
        "pub struct W;\n\nimpl Default for W {\n    fn default() -> Self {\n        W\n    }\n}\n",
    );
    refused(
        r,
        &["src/util.rs::W[Default]", "src/dest.rs"],
        "E-MOVE-SYMBOL-EXISTS",
    );
    // another impl of the type in the destination already has a member of that name: it would be respelled
    write(
        r,
        "src/dest.rs",
        "pub struct W;\n\npub trait Tr {\n    fn default(&self);\n}\n\nimpl Tr for W {\n    fn default(&self) {}\n}\n\nimpl W {\n    fn other() {}\n}\n",
    );
    let (code, text) = frob(
        r,
        &["refactor", "move", "src/util.rs::W[Default]", "src/dest.rs"],
    );
    assert_eq!(code, 2, "{text}");
    assert!(
        text.contains("E-MOVE-SYMBOL-EXISTS") || text.contains("E-MOVE-SYMBOL-QUALIFIED"),
        "{text}"
    );
}

// frob:tests crates/frob/src/refactor_move_symbol.rs::impl_block_moves
#[test]
fn source_done_finds_the_members_in_the_destination_block_and_judges_pins_by_the_new_spelling() {
    let dir = blocks_fixture();
    let r = dir.path();
    write(
        r,
        "src/dest.rs",
        "pub struct W;\n\nimpl Default for W {\n    fn default() -> Self {\n        W\n    }\n}\n",
    );
    write(
        r,
        "src/util.rs",
        &BLOCKS.replace(
            "impl Default for W {\n    fn default() -> Self {\n        W\n    }\n}\n\n",
            "",
        ),
    );
    let data = plan_json(
        r,
        &["--apply", "--source-done"],
        "src/util.rs::W[Default]",
        "src/dest.rs",
    );
    assert_eq!(data["applied"], true, "{data:#}");
    assert_eq!(
        data["to"], "src/dest.rs::W[Default], src/dest.rs::W.default",
        "{data:#}"
    );
    let t = read(r, "src/util_test.rs");
    assert!(t.contains("frob:tests src/dest.rs::W.default\n"), "{t}");
    assert!(t.contains("frob:tests src/dest.rs::W[Default]\n"), "{t}");
}

// frob:tests crates/frob/src/refactor_move_symbol.rs::run
#[test]
fn a_block_move_apply_needs_a_lease_and_writes_nothing_without_one() {
    let dir = blocks_fixture();
    let r = dir.path();
    let before = read(r, "src/util_test.rs");
    let (code, text) = super::refactor_list::frob_raw(
        r,
        &[
            "refactor",
            "move",
            "src/util.rs::W[Default]",
            "src/dest.rs",
            "--apply",
        ],
    );
    assert_ne!(code, 0, "{text}");
    assert!(
        text.contains("E-REFACTOR-NOT-LEASED") || text.contains("lease"),
        "{text}"
    );
    assert_eq!(read(r, "src/util_test.rs"), before);
}
