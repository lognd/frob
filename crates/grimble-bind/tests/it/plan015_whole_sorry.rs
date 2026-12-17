//! A whole-body `sorry` stands in for PLAN004 and PLAN005 (grmb-spec 15.3).

use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

fn bind(src: &str) -> Binding {
    let dir = tempfile::tempdir().expect("tempdir");
    let model = ModelFiles::new().with_file("model.grmb", src.as_bytes().to_vec());
    grimble_bind::bind(&BindInput {
        root: dir.path(),
        entries: &[],
        model: &model,
        modeled: &[],
        strict: false,
        rename_min_tokens: 12,
        ledger_dir: "tickets",
    })
}

fn about<'a>(b: &'a Binding, name: &str) -> Vec<&'a str> {
    b.findings
        .iter()
        .filter(|f| (f.rule == "PLAN004" || f.rule == "PLAN005") && f.anchor.ends_with(name))
        .map(|f| f.rule)
        .collect()
}

const SRC: &str = r#"grimble = "2";
module m;

system s {
  actor customer : human;
  goal customer { attr dimension = action; buy; }
  step customer.lands;
  scenario sc satisfies customer.buy { customer.lands -> end ok; }
  impl a.held for sc sorry because="later";
  impl a.open for sc {
    chain { }
  }
}
"#;

const SCENARIO: &str = r#"grimble = "2";
module m;

system s {
  actor customer : human;
  goal customer { attr dimension = action; buy; }
  step customer.lands;
  scenario held satisfies customer.buy sorry because="later";
  scenario open satisfies customer.buy { customer.lands -> end ok; }
}
"#;

// frob:ticket 01M9P4MWZP7CE540GXTC7F8D6V
// frob:tests crates/grimble-model/src/plan_index.rs::scenario
#[test]
fn a_whole_body_scenario_sorry_raises_no_plan005() {
    let b = bind(SCENARIO);
    assert!(about(&b, "s.held").is_empty(), "{:?}", b.findings);
    assert!(
        !about(&b, "s.open").is_empty(),
        "the unverified sibling scenario keeps PLAN005: {:?}",
        b.findings
    );
}

// frob:ticket 01M9P4MW7DT6DD27VXKAZY03GM
// frob:tests crates/grimble-bind/src/plan.rs::typed_obligations
#[test]
fn a_whole_body_impl_sorry_raises_neither_plan004_nor_plan005() {
    let b = bind(SRC);
    assert!(about(&b, "a.held").is_empty(), "{:?}", b.findings);
    assert!(
        !about(&b, "a.open").is_empty(),
        "the unwritten sibling impl keeps its obligations: {:?}",
        b.findings
    );
}
