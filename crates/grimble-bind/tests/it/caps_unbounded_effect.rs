//! `unbounded-effect/<cause>` (docs/design/grimble/unknown-callee.md sections 2 and 5): each
//! undecidable CAP001 finding names its cause, the renamed stand-in is parked by an accept that
//! names it, and `arbitrary-execution` is never parked by an `accept`.

// frob:ticket 01MA0FFN61Z9JR680WMNXDP62M

use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

const TABLE: &str = "pub trait Table { fn get(&self, k: &str) -> Option<String>; }\npub fn lookup<T: Table>(t: &T) -> Option<String> {\n    t.get(\"version\")\n}\n";
const SHELL: &str = "c=r\n$c\"m\" -rf x\n";
const EVAL: &str = "def go(s):\n    eval(s)\n";

fn bind(path: &str, src: &str, extra: &str) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("src")).unwrap();
    std::fs::create_dir_all(dir.path().join("design")).unwrap();
    std::fs::write(dir.path().join(path), src).unwrap();
    let model = format!(
        "grimble = \"2\";\nmodule m;\nnode a : trusted {{\n  owns \"src/**\";\n  {extra}\n}}\n"
    );
    std::fs::write(dir.path().join("design/model.grmb"), &model).unwrap();
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
    let mf = ModelFiles::new().with_file("design/model.grmb", model.into_bytes());
    grimble_bind::bind(&BindInput {
        root: dir.path(),
        entries: &walked.files,
        model: &mf,
        modeled: &[],
        strict: false,
        rename_min_tokens: 12,
        ledger_dir: "tickets",
    })
}

/// Messages of the findings of `rule`.
fn messages(b: &Binding, rule: &str) -> Vec<String> {
    b.findings
        .iter()
        .filter(|f| f.rule == rule)
        .map(|f| f.message.clone())
        .collect()
}

fn accept(atom: &str, at: &str, reason: Option<&str>) -> String {
    let reason = reason.map(|r| format!(" reason=\"{r}\"")).unwrap_or_default();
    format!(
        "accept CAP001 atom=\"{atom}\" at=\"{at}\" owner=lognd until=2999-01-01 because=\"x\"{reason};"
    )
}

// frob:tests crates/grimble-bind/src/caps.rs::pass_hint
#[test]
fn an_untyped_receiver_names_bounded_candidates() {
    let m = messages(&bind("src/lib.rs", TABLE, ""), "CAP001");
    assert!(
        m.iter().any(|m| m.contains("(unbounded-effect/bounded-candidates)")
            && m.contains("reason=\"unresolved-edge\"")),
        "{m:?}"
    );
}

// frob:tests crates/grimble-bind/src/caps.rs::vocab_hits
#[test]
fn a_computed_callee_is_opaque_value_and_an_accept_naming_it_parks_it() {
    let m = messages(&bind("src/a.sh", SHELL, ""), "CAP001");
    assert!(
        m.iter().any(|m| m.contains("`unbounded-effect/opaque-value`")
            && m.contains("(unbounded-effect/opaque-value)")),
        "{m:?}"
    );
    let parked = bind(
        "src/a.sh",
        SHELL,
        &accept(
            "unbounded-effect/opaque-value",
            "src/a.sh",
            Some("unresolved-edge"),
        ),
    );
    assert!(messages(&parked, "CAP001").is_empty(), "{:?}", parked.findings);
    assert!(messages(&parked, "CAP009").is_empty(), "{:?}", parked.findings);
}

// frob:tests crates/grimble-bind/src/model.rs::silencer
#[test]
fn the_old_spelling_parks_nothing() {
    let b = bind(
        "src/a.sh",
        SHELL,
        &accept("unknown-callee", "src/a.sh", Some("unresolved-edge")),
    );
    assert_eq!(messages(&b, "CAP001").len(), 1, "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/caps.rs::decided_hint
#[test]
fn an_evaluator_is_arbitrary_execution() {
    let m = messages(&bind("src/a.py", EVAL, ""), "CAP001");
    assert!(
        m.iter().any(|m| m.contains("unbounded-effect/arbitrary-execution")
            && m.contains("never parked by an `accept`")),
        "{m:?}"
    );
}

// frob:tests crates/grimble-bind/src/caps.rs::cap009
#[test]
fn no_accept_parks_arbitrary_execution() {
    let bare = bind("src/a.py", EVAL, "");
    let before = messages(&bare, "CAP001").len();
    assert!(before >= 1, "{:?}", bare.findings);
    for (atom, reason) in [
        ("code.eval", None),
        ("code.eval", Some("unresolved-edge")),
        ("unbounded-effect/arbitrary-execution", Some("unresolved-edge")),
    ] {
        let b = bind("src/a.py", EVAL, &accept(atom, "src/a.py", reason));
        assert_eq!(messages(&b, "CAP001").len(), before, "{atom}: {:?}", b.findings);
        let refused = messages(&b, "CAP009");
        assert!(
            refused.iter().any(|m| m.contains("never acceptable")),
            "{atom}: {refused:?}"
        );
    }
}
