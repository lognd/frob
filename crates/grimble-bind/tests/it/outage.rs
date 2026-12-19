//! Outage claims (language-v2.md 9, slice L12): `survives` and `survives all but` judged per scenario
//! from the arms over the variants a crossing can raise; undecided sets never pass; FLOW012 and the
//! FLOW008 `outage` slack.

// frob:ticket 01MA5Q7EBJYZKEX23T5HQDM8HT

use std::collections::BTreeMap;

use gob_ir::error_flow::{ErrorFacts, RustErrorType};
use grimble_bind::{BindFinding, BindInput, Binding};
use grimble_model::ModelFiles;

fn run(model: &str, decided: &[&str]) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    let files = [
        ("design/m.grmb", model),
        ("api/__init__.py", ""),
        ("api/routes.py", "def route():\n    return 1\n"),
        ("web/__init__.py", ""),
        (
            "web/run.py",
            "def run():\n    from api.routes import route\n    return route()\n",
        ),
    ];
    let mut mf = ModelFiles::new();
    for (rel, text) in files {
        let p = dir.path().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, text).unwrap();
        if rel.rsplit_once('.').is_some_and(|(_, e)| e == "grmb") {
            mf = mf.with_file(rel, text.as_bytes().to_vec());
        }
    }
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
    let input = BindInput {
        root: dir.path(),
        entries: &walked.files,
        model: &mf,
        modeled: &[],
        strict: false,
        rename_min_tokens: 12,
        ledger_dir: "tickets",
    };
    let mut facts = BTreeMap::new();
    if !decided.is_empty() {
        let probe = grimble_bind::model::load(&mf);
        for w in probe.plan.iter().flat_map(|p| p.node.waypoints.iter()) {
            facts.insert(
                w.anchor.clone(),
                ErrorFacts::rust(&RustErrorType::ClosedEnum {
                    name: "E".to_owned(),
                    variants: decided.iter().map(|s| (*s).to_owned()).collect(),
                }),
            );
        }
    }
    grimble_bind::bind_with_error_facts(&input, &facts)
}

fn of<'b>(b: &'b Binding, rule: &str) -> Vec<&'b BindFinding> {
    b.findings.iter().filter(|f| f.rule == rule).collect()
}

fn model(arms: &str, claim: &str, goal_extra: &str) -> String {
    format!(
        "grimble = \"2\";\nmodule m;\n\
system s {{\n  actor customer : human;\n  goal customer {{ attr dimension = action; buy {{ {goal_extra} }} }}\n  step system.start;\n  step system.pay : {{ ok, declined }};\n  scenario sc satisfies customer.buy {{\n    system.start -> system.pay => {{\n{arms}\n    }}\n  }}\n}}\n\
impl system.start for sc {{ handler \"web/run.py::run\"; in node web; }}\n\
impl system.pay for sc {{ handler \"web/run.py::run\"; in node web; chain {{ call c \"web/run.py::run\" {{ Declined => declined; }} }} }}\n\
node web : trusted {{ kind component; owns \"web/**\"; }}\n\
node api : trusted {{ kind service; owns \"api/**\"; surface \"api/**\"; }}\n\
node d : trusted {{ owns \"design/**\"; }}\n\
flow f : web calls api {{ sends Public; returns Public; }}\n\
claim k {{ {claim} }}\n"
    )
}

const FAIL: &str = "      ok => end ok;\n      declined => end err(declined);";
const OK: &str = "      ok => end ok;\n      declined => end ok;";

#[test]
// frob:tests crates/grimble-bind/src/outage.rs::evaluate
fn uniformly_failing_arms_over_a_certain_crossing_refute() {
    let b = run(
        &model(FAIL, "s.customer.buy survives api;", ""),
        &["Declined"],
    );
    assert!(!of(&b, "CLAIM001").is_empty(), "{:#?}", b.findings);
}

#[test]
// frob:tests crates/grimble-bind/src/outage.rs::evaluate
fn production_facts_are_undecided_so_all_ok_arms_never_pass() {
    let b = run(&model(OK, "s.customer.buy survives api;", ""), &[]);
    assert!(of(&b, "CLAIM001").is_empty(), "{:#?}", b.findings);
    assert!(!of(&b, "CLAIM003").is_empty(), "{:#?}", b.findings);
}

#[test]
// frob:tests crates/grimble-bind/src/outage.rs::judge
fn decided_set_with_ok_arms_holds() {
    let b = run(
        &model(OK, "s.customer.buy survives api;", ""),
        &["Declined"],
    );
    assert!(of(&b, "CLAIM001").is_empty(), "{:#?}", b.findings);
    assert!(of(&b, "CLAIM003").is_empty(), "{:#?}", b.findings);
}

#[test]
// frob:tests crates/grimble-bind/src/outage.rs::judge
fn the_fault_edge_never_survives() {
    // `Other` has no outcome map, so it takes the fault edge, which no policy action ends ok
    let b = run(&model(OK, "s.customer.buy survives api;", ""), &["Other"]);
    assert!(!of(&b, "CLAIM001").is_empty(), "{:#?}", b.findings);
}

#[test]
// frob:tests crates/grimble-bind/src/outage.rs::evaluate
fn critical_goal_without_a_claim_is_flow012_with_the_fix_line() {
    let b = run(&model(FAIL, "", "critical;"), &["Declined"]);
    let hits = of(&b, "FLOW012");
    assert_eq!(hits.len(), 1, "{:#?}", b.findings);
    assert!(
        hits[0].message.contains("survives all but"),
        "{:?}",
        hits[0]
    );
}

#[test]
// frob:tests crates/grimble-bind/src/outage.rs::evaluate
fn stale_all_but_entry_is_flow008_outage() {
    let b = run(
        &model(FAIL, "s.customer.buy survives all but api, web;", ""),
        &["Declined"],
    );
    assert!(
        of(&b, "FLOW008")
            .iter()
            .any(|f| f.message.contains("outage")),
        "{:#?}",
        b.findings
    );
}

#[test]
// frob:tests crates/grimble-bind/src/outage.rs::judge
fn arms_that_differ_over_a_decided_set_are_claim003_variant_mixed() {
    let arms = "      ok => end ok;\n      declined => end ok;\n      _ => end err(declined);";
    let b = run(
        &model(arms, "s.customer.buy survives api;", ""),
        &["Declined", "Other"],
    );
    assert!(of(&b, "CLAIM001").is_empty(), "{:#?}", b.findings);
    assert!(
        of(&b, "CLAIM003")
            .iter()
            .any(|f| f.message.contains("variant-mixed")),
        "{:#?}",
        b.findings
    );
}

#[test]
// frob:tests crates/grimble-bind/src/outage.rs::evaluate
fn a_unit_the_scenario_never_crosses_into_survives() {
    let b = run(
        &model(FAIL, "s.customer.buy survives web;", ""),
        &["Declined"],
    );
    assert!(of(&b, "CLAIM001").is_empty(), "{:#?}", b.findings);
}

#[test]
// frob:tests crates/grimble-bind/src/outage.rs::evaluate
fn explain_rows_list_the_unit_a_scenario_does_not_survive() {
    let b = run(
        &model(FAIL, "s.customer.buy survives api;", ""),
        &["Declined"],
    );
    assert!(
        b.outage
            .iter()
            .any(|r| r.unit == "node/api" && r.status == "lost"),
        "{:?}",
        b.outage
    );
}

// frob:ticket 01MA781YQY7G2FHJ3T72VK0NDP
fn shipped(m: &str) -> String {
    m.replace("owns \"web/**\"; }", "owns \"web/**\"; ships with api; }")
}

#[test]
// frob:tests crates/grimble-bind/src/outage.rs::merge_shipmates
fn shipmates_are_one_outage_unit() {
    let claim = "s.customer.buy survives web;";
    let alone = run(&model(FAIL, claim, ""), &["Declined"]);
    assert!(of(&alone, "CLAIM001").is_empty(), "{:#?}", alone.findings);
    let joined = run(&shipped(&model(FAIL, claim, "")), &["Declined"]);
    let refuted = of(&joined, "CLAIM001");
    assert_eq!(refuted.len(), 1, "{:#?}", joined.findings);
    assert!(refuted[0].message.contains("ships with `api`"));
}

#[test]
// frob:tests crates/grimble-bind/src/outage.rs::merge_shipmates
fn ships_with_stays_unresolved_and_required_beside_a_survives_claim() {
    let m = shipped(&model(OK, "s.customer.buy survives web;", ""));
    let b = run(&m, &["Declined"]);
    let f = of(&b, "FLOW016");
    assert_eq!(f.len(), 1, "{:#?}", b.findings);
    assert!(f[0].required);
}
