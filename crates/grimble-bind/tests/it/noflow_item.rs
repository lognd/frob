//! The automatic `static` item of a `noflow A -> B` claim: issued with no code edge in either
//! direction, defeated by an edge either way, withdrawn by a declared flow, never issued while the
//! call graph is undecided (evidence-strength.md 4).

// frob:ticket 01MA229YD4EH1BSHMWT61SKQEM

use grimble_bind::NoflowItem;
use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

const NODES: &str = "grimble = \"2\";\nmodule m;\nnode a : trusted {\n  owns \"src/a/**\";\n}\nnode b : trusted {\n  owns \"src/b/**\";\n}\n";
const CLAIM: &str = "claim k {\n  never a flows to b;\n}\n";

const A_LEAF: (&str, &str) = ("src/a/x.rs", "pub fn go() -> u32 {\n    1\n}\n");
const B_LEAF: (&str, &str) = ("src/b/y.rs", "pub fn serve() -> u32 {\n    2\n}\n");
const A_CALLS_B: (&str, &str) = (
    "src/a/x.rs",
    "use crate::b::y::serve;\n\npub fn go() -> u32 {\n    serve()\n}\n",
);
const B_CALLS_A: (&str, &str) = (
    "src/b/y.rs",
    "use crate::a::x::go;\n\npub fn serve() -> u32 {\n    go()\n}\n",
);

fn bind_with(model: &str, files: &[(&str, &str)]) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("design")).unwrap();
    for (rel, text) in files {
        let p = dir.path().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
    std::fs::write(dir.path().join("design/m.grmb"), model).unwrap();
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
    let files = ModelFiles::new().with_file("design/m.grmb", model.as_bytes().to_vec());
    grimble_bind::bind(&BindInput {
        root: dir.path(),
        entries: &walked.files,
        model: &files,
        modeled: &[],
        strict: false,
        rename_min_tokens: 12,
        ledger_dir: "tickets",
    })
}

fn item(model: &str, files: &[(&str, &str)]) -> NoflowItem {
    let b = bind_with(model, files);
    b.noflow_items
        .get("claim/k")
        .unwrap_or_else(|| panic!("no item: {:?}", b.noflow_items))
        .clone()
}

// frob:tests crates/grimble-bind/src/noflow.rs::judge
#[test]
fn no_edge_either_way_issues_the_item() {
    let got = item(&format!("{NODES}{CLAIM}"), &[A_LEAF, B_LEAF]);
    assert_eq!(got, NoflowItem::Issued);
    assert!(got.counts());
}

// frob:tests crates/grimble-bind/src/noflow.rs::judge
#[test]
fn an_edge_from_a_to_b_defeats_the_item() {
    let got = item(&format!("{NODES}{CLAIM}"), &[A_CALLS_B, B_LEAF]);
    assert!(matches!(got, NoflowItem::Refuted(_)), "{got:?}");
    assert!(!got.counts());
}

// frob:tests crates/grimble-bind/src/noflow.rs::judge
#[test]
fn an_edge_from_b_to_a_defeats_the_item_too() {
    let got = item(&format!("{NODES}{CLAIM}"), &[A_LEAF, B_CALLS_A]);
    assert!(matches!(got, NoflowItem::Refuted(_)), "{got:?}");
}

// frob:tests crates/grimble-bind/src/noflow.rs::judge
#[test]
fn a_declared_flow_b_to_a_withdraws_the_item_rather_than_refuting() {
    let model = format!("{NODES}flow back : b writes a {{ sends Public; }}\n{CLAIM}");
    let got = item(&model, &[A_LEAF, B_CALLS_A]);
    assert!(
        matches!(&got, NoflowItem::Withdrawn(f) if f.contains("back")),
        "{got:?}"
    );
    assert!(!got.counts());
}

// frob:tests crates/grimble-bind/src/noflow.rs::judge
#[test]
fn a_declared_flow_a_to_b_withdraws_the_item() {
    let model = format!("{NODES}flow fwd : a writes b {{ sends Public; }}\n{CLAIM}");
    let got = item(&model, &[A_LEAF, B_LEAF]);
    assert!(matches!(got, NoflowItem::Withdrawn(_)), "{got:?}");
}

// frob:tests crates/grimble-bind/src/noflow.rs::judge
#[test]
fn a_flow_between_other_nodes_does_not_withdraw() {
    let model = format!(
        "{NODES}node c : trusted {{\n  owns \"src/c/**\";\n}}\nflow other : a writes c {{ sends Public; }}\n{CLAIM}"
    );
    let got = item(&model, &[A_LEAF, B_LEAF, ("src/c/z.rs", "pub fn z() {}\n")]);
    assert_eq!(got, NoflowItem::Issued);
}

// frob:tests crates/grimble-bind/src/noflow.rs::judge
#[test]
fn a_node_that_owns_no_code_leaves_the_item_unresolved() {
    let got = item(&format!("{NODES}{CLAIM}"), &[A_LEAF]);
    assert!(matches!(got, NoflowItem::Unresolved(_)), "{got:?}");
    assert!(!got.counts());
}

// frob:tests crates/grimble-bind/src/noflow.rs::judge
#[test]
fn a_file_no_adapter_reads_leaves_the_item_unresolved() {
    let got = item(
        &format!("{NODES}{CLAIM}"),
        &[A_LEAF, B_LEAF, ("src/a/hidden.zig", "pub fn f() void {}\n")],
    );
    assert!(matches!(got, NoflowItem::Unresolved(_)), "{got:?}");
}

// frob:tests crates/grimble-bind/src/noflow.rs::judge
#[test]
fn an_edge_inside_one_node_does_not_defeat_the_item() {
    let a = (
        "src/a/x.rs",
        "pub fn go() -> u32 {\n    helper()\n}\n\nfn helper() -> u32 {\n    1\n}\n",
    );
    assert_eq!(
        item(&format!("{NODES}{CLAIM}"), &[a, B_LEAF]),
        NoflowItem::Issued
    );
}
