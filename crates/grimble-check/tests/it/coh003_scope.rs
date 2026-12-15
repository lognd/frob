//! COH003 scopes a callee name to the unit's own crate: a same-named private helper elsewhere cannot place it.

// frob:ticket 01M9WV73N1PRGMC7VDTQHWEDJ0

use gob_ir::{NodeId, Operator, Universal};
use gob_symbols::{Folded, fold_file};
use gob_walk::{Digest, FileEntry, LanguageHint};
use grimble_check::coh003::{Coh003, Coh003Unresolved, coh003, coh003_in_scope};
use grimble_check::layers::{Definitions, ModelLayers, coh003_options, definitions, scope_of};

const CALLER: &str =
    "def f(order):\n    total = price_order(order)\n    head = helper()\n    return total, head\n";
const PRICE: &str = "def price_order(order):\n    return order\n";
const HELPER: &str = "def helper():\n    return 1\n";

fn fold(path: &str, text: &str) -> Folded {
    let entry = FileEntry {
        path: path.to_owned(),
        size: text.len() as u64,
        digest: Digest::of(text.as_bytes()),
        language: LanguageHint::from_path(path),
    };
    fold_file(&entry, text).expect("fold")
}

fn defs() -> Vec<Definitions> {
    [
        ("crates/a/src/top.py", format!("{CALLER}{PRICE}")),
        ("crates/a/src/x/y/h.py", HELPER.to_owned()),
        ("crates/b/src/z/w/v/h.py", HELPER.to_owned()),
    ]
    .iter()
    .map(|(p, t)| definitions(p, &fold(p, t)))
    .collect()
}

fn unit_f(folded: &Folded) -> NodeId {
    folded
        .term
        .ids()
        .find(|&i| {
            matches!(folded.term.node(i).op(), Operator::Universal(Universal::Unit { kind, .. }) if kind == "function")
                && folded.term.node(i).name() == Some("f")
        })
        .expect("function f")
}

// frob:tests crates/grimble-check/src/layers.rs::scope_of
#[test]
fn scope_is_the_crate_directory() {
    assert_eq!(scope_of("crates/a/src/top.py"), "crates/a");
    assert_eq!(scope_of("tools/x/y.py"), "tools");
    assert_eq!(scope_of("top.py"), "");
}

// frob:tests crates/grimble-check/src/coh003.rs::coh003_in_scope
#[test]
fn same_named_helper_in_another_crate_does_not_unplace_the_local_one() {
    let opts = coh003_options(&ModelLayers::default(), &defs());
    let folded = fold("crates/a/src/top.py", CALLER);
    let unit = unit_f(&folded);
    let global = coh003(&folded.term, "python", unit, &opts);
    assert!(
        matches!(
            global,
            Coh003::Unresolved(Coh003Unresolved::UnknownCallees { .. })
        ),
        "unscoped lookup sees disagreeing definitions: {global:?}"
    );
    let scoped = coh003_in_scope(&folded.term, "python", unit, &opts, Some("crates/a"));
    assert!(
        matches!(scoped, Coh003::Fire { spread: 2, .. }),
        "got {scoped:?}"
    );
}
