//! VMOD021: a critical obligation needs counting evidence of two distinct kinds (evidence-strength.md 5, slice 4b).
//! `critical;` is written, inherited from a goal under an actor, or derived (a boundary; a retried `idempotent`
//! step whose impl writes). A normal obligation with one kind, and an unmet one, never fire it.

// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ

use std::fmt::Write as _;

use gob_rules::Severity;
use grimble_bind::{BindFinding, BindInput, Binding};
use grimble_model::ModelFiles;

/// The unit under test.
const APP: (&str, &str) = ("app.py", "def run(n):\n    return n\n");

/// One example test and one property test, both asserting and both calling the unit.
const TESTS: (&str, &str) = (
    "tests/test_a.py",
    "from hypothesis import given, strategies as st\nfrom app import run\n\n\ndef test_a():\n    assert run(1) == 1\n\n\n@given(st.integers())\ndef test_p(n):\n    r = run(n)\n    assert r == n\n",
);

const EX: &str = "tests/test_a.py::test_a";
const PROP: &str = "tests/test_a.py::test_p";

fn bind_src(src: &str, files: &[(&str, &str)]) -> Binding {
    let dir = tempfile::tempdir().expect("tempdir");
    for (rel, text) in files {
        let p = dir.path().join(rel);
        std::fs::create_dir_all(p.parent().expect("parent")).expect("mkdir");
        std::fs::write(p, text).expect("write");
    }
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).expect("walk");
    let model = ModelFiles::new().with_file("model.grmb", src.as_bytes().to_vec());
    grimble_bind::bind(&BindInput {
        root: dir.path(),
        entries: &walked.files,
        model: &model,
        modeled: &[],
        strict: false,
        rename_min_tokens: 12,
        ledger_dir: "tickets",
    })
}

/// The VMOD021 findings whose anchor ends with `end`.
fn vmod021<'b>(b: &'b Binding, end: &str) -> Vec<&'b BindFinding> {
    b.findings
        .iter()
        .filter(|f| f.rule == "VMOD021" && f.anchor.ends_with(end))
        .collect()
}

/// One `verified_by` line per selector, each ending with `suffix`.
fn clauses(sels: &[&str], suffix: &str) -> String {
    sels.iter().fold(String::new(), |mut acc, s| {
        writeln!(acc, "    verified_by \"{s}\"{suffix};").ok();
        acc
    })
}

fn verified(sels: &[&str]) -> String {
    clauses(sels, "")
}

/// A model where the goal `buy` carries `goal_extra`, the scenario `sc_extra` and the impl `impl_extra`.
fn planning(goal_extra: &str, sc_extra: &str, impl_extra: &str) -> String {
    format!(
        "grimble = \"2\";\nmodule m;\n\nsystem s {{\n  actor customer : human;\n  goal customer {{ attr dimension = action; buy {{ {goal_extra} }} }}\n  step customer.lands;\n  scenario sc satisfies customer.buy {{\n    customer.lands -> end ok;\n{sc_extra}  }}\n  impl customer.lands for sc {{\n    ui \"app.py::run\";\n{impl_extra}  }}\n}}\n"
    )
}

// frob:tests crates/grimble-bind/src/plan.rs::own_shortfall
#[test]
fn a_critical_impl_with_one_kind_fires_and_two_kinds_pass() {
    let one = planning(
        "",
        &verified(&[EX]),
        &format!("    critical;\n{}", verified(&[EX])),
    );
    let b = bind_src(&one, &[APP, TESTS]);
    let hits = vmod021(&b, "impl/s.sc.customer.lands");
    assert_eq!(hits.len(), 1, "{:?}", b.findings);
    assert_eq!(hits[0].severity, Severity::Error);
    assert!(
        hits[0].message.contains("has 1 of 2: test"),
        "{}",
        hits[0].message
    );
}

// frob:tests crates/grimble-bind/src/plan.rs::own_shortfall
#[test]
fn a_critical_impl_with_two_kinds_passes() {
    let two = planning(
        "",
        &verified(&[EX]),
        &format!("    critical;\n{}", verified(&[EX, PROP])),
    );
    let b = bind_src(&two, &[APP, TESTS]);
    assert!(vmod021(&b, "").is_empty(), "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/plan.rs::critical_obs
#[test]
fn a_normal_owner_with_one_kind_is_silent() {
    let src = planning("", &verified(&[EX]), &verified(&[EX]));
    let b = bind_src(&src, &[APP, TESTS]);
    assert!(vmod021(&b, "").is_empty(), "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/plan.rs::critical_obs
#[test]
fn an_unmet_critical_obligation_is_plan005_not_vmod021() {
    let src = planning("", &verified(&[EX]), "    critical;\n");
    let b = bind_src(&src, &[APP, TESTS]);
    assert!(vmod021(&b, "").is_empty(), "{:?}", b.findings);
    assert!(
        b.findings
            .iter()
            .any(|f| f.rule == "PLAN005" && f.anchor.ends_with("impl/s.sc.customer.lands")),
        "{:?}",
        b.findings
    );
}

// frob:tests crates/grimble-bind/src/tier.rs::critical_owners
#[test]
fn a_critical_goal_under_an_actor_passes_it_to_the_scenario_that_realizes_it_not_to_the_impl() {
    let src = planning("critical;", &verified(&[EX]), &verified(&[EX]));
    let b = bind_src(&src, &[APP, TESTS]);
    let sc = vmod021(&b, "scenario/s.sc");
    assert_eq!(sc.len(), 1, "{:?}", b.findings);
    assert!(sc[0].message.contains("realizes goal"), "{}", sc[0].message);
    assert!(
        vmod021(&b, "impl/s.sc.customer.lands").is_empty(),
        "critical never descends to every impl: {:?}",
        b.findings
    );
}

// frob:tests crates/grimble-bind/src/tier.rs::critical_owners
#[test]
fn a_critical_goal_met_by_two_kinds_on_its_scenario_is_silent() {
    let fixed = planning("critical;", &verified(&[EX, PROP]), &verified(&[EX]));
    let b = bind_src(&fixed, &[APP, TESTS]);
    assert!(vmod021(&b, "").is_empty(), "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/tier.rs::critical_owners
#[test]
fn a_critical_spec_goal_passes_to_its_nested_goal_but_not_to_a_scenario() {
    let src = "grimble = \"2\";\nmodule m;\n\nsystem s {\n  actor customer : human;\n  goal customer { attr dimension = action; buy; }\n  goal customer.buy { attr dimension = how; fast { critical; } }\n  goal customer.buy.fast { attr dimension = way; card { verified_by \"tests/test_a.py::test_a\"; } }\n  step customer.lands;\n  scenario sc satisfies customer.buy.fast.card {\n    customer.lands -> end ok;\n    verified_by \"tests/test_a.py::test_a\";\n  }\n  impl customer.lands for sc {\n    ui \"app.py::run\";\n    verified_by \"tests/test_a.py::test_a\";\n  }\n}\n";
    let b = bind_src(src, &[APP, TESTS]);
    let nested = vmod021(&b, "goal/s.customer.buy.fast.card");
    assert_eq!(nested.len(), 1, "{:?}", b.findings);
    assert!(
        nested[0].message.contains("under goal"),
        "{}",
        nested[0].message
    );
    assert!(
        vmod021(&b, "scenario/s.sc").is_empty(),
        "a spec goal is another reach level than a scenario: {:?}",
        b.findings
    );
}

/// A scenario with a collected pair `system.pay.declined`, covered by `cover`, realizing a goal that is `goal_extra`.
fn arms(goal_extra: &str, cover: &[&str]) -> String {
    let covers = clauses(cover, " for system.pay.declined");
    format!(
        "grimble = \"2\";\nmodule m;\n\nsystem s {{\n  actor customer : human;\n  goal customer {{ attr dimension = action; buy {{ {goal_extra} }} }}\n  step customer.lands;\n  step system.pay : {{ ok, declined }};\n  scenario sc satisfies customer.buy fails with {{ declined }} {{\n    customer.lands -> system.pay -!> end ok;\n    verified_by \"{EX}\";\n    verified_by \"{PROP}\";\n{covers}  }}\n  impl customer.lands for sc {{\n    ui \"app.py::run\";\n    verified_by \"{EX}\";\n  }}\n  impl system.pay for sc {{\n    handler \"app.py::run\";\n    verified_by \"{EX}\";\n  }}\n}}\n"
    )
}

// frob:tests crates/grimble-bind/src/plan.rs::arm_shortfalls
#[test]
fn a_critical_scenario_passes_it_to_its_arms() {
    let b = bind_src(&arms("critical;", &[EX]), &[APP, TESTS]);
    let hits: Vec<_> = vmod021(&b, "scenario/s.sc")
        .into_iter()
        .filter(|f| f.message.contains("pay.declined of scenario sc"))
        .collect();
    assert_eq!(hits.len(), 1, "{:?}", b.findings);
    let b = bind_src(&arms("critical;", &[EX, PROP]), &[APP, TESTS]);
    assert!(vmod021(&b, "").is_empty(), "{:?}", b.findings);
    let b = bind_src(&arms("", &[EX]), &[APP, TESTS]);
    assert!(
        vmod021(&b, "").is_empty(),
        "a normal arm needs one kind: {:?}",
        b.findings
    );
}

/// A model whose `system.charge` is `idempotent`, under `policy`, with one impl citing `ev` for idempotent.
fn idempotent(policy: &str, ev: &[&str], handler: &str) -> String {
    let covers = clauses(ev, " for idempotent");
    format!(
        "grimble = \"2\";\nmodule m;\n\nsystem s {{\n  {policy}\n  actor customer : human;\n  goal customer {{ attr dimension = action; buy; }}\n  step customer.lands;\n  step system.charge idempotent;\n  scenario sc satisfies customer.buy {{\n    customer.lands -> system.charge -> end ok;\n    verified_by \"tests/test_pay.py::test_a\";\n  }}\n  impl customer.lands for * {{\n    ui \"peek.py::peek\";\n    verified_by \"tests/test_pay.py::test_peek\";\n  }}\n  impl system.charge for * {{\n    handler \"{handler}\";\n    verified_by \"tests/test_pay.py::test_a\";\n{covers}  }}\n}}\n"
    )
}

/// `charge` writes a file.
const PAY: (&str, &str) = (
    "pay.py",
    "import os\n\n\ndef charge(order):\n    os.remove(order)\n    return order\n",
);

/// `peek` only reads its argument, in a file with no write.
const PEEK: (&str, &str) = ("peek.py", "def peek(order):\n    return order\n");

/// A repeated-call test of each unit, and a property test of `charge`.
const PAY_TESTS: (&str, &str) = (
    "tests/test_pay.py",
    "from hypothesis import given, strategies as st\nfrom pay import charge\nfrom peek import peek\n\n\ndef test_a():\n    charge(\"o\")\n    assert charge(\"o\") == \"o\"\n\n\ndef test_peek():\n    peek(\"o\")\n    assert peek(\"o\") == \"o\"\n\n\n@given(st.text())\ndef test_p(o):\n    charge(o)\n    assert charge(o) == o\n",
);

const RETRY: &str = "on_fault retry max 2 else propagate;";

// frob:tests crates/grimble-bind/src/plan.rs::idempotent_shortfall
#[test]
fn a_retried_idempotent_step_whose_impl_writes_is_critical() {
    let src = idempotent(RETRY, &["tests/test_pay.py::test_a"], "pay.py::charge");
    let b = bind_src(&src, &[PAY, PEEK, PAY_TESTS]);
    let hits = vmod021(&b, "impl/s._.system.charge");
    assert_eq!(hits.len(), 1, "{:?}", b.findings);
    assert!(
        hits[0].message.contains("a retry repeats"),
        "{}",
        hits[0].message
    );
}

// frob:tests crates/grimble-bind/src/plan.rs::idempotent_shortfall
#[test]
fn a_retried_idempotent_write_with_two_kinds_passes() {
    let both = idempotent(
        RETRY,
        &["tests/test_pay.py::test_a", "tests/test_pay.py::test_p"],
        "pay.py::charge",
    );
    let b = bind_src(&both, &[PAY, PEEK, PAY_TESTS]);
    assert!(vmod021(&b, "").is_empty(), "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/plan.rs::idempotent_critical
#[test]
fn a_repeated_read_is_normal_tier() {
    let read = idempotent(RETRY, &["tests/test_pay.py::test_peek"], "peek.py::peek");
    let b = bind_src(&read, &[PAY, PEEK, PAY_TESTS]);
    assert!(vmod021(&b, "").is_empty(), "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/plan.rs::idempotent_critical
#[test]
fn an_unretried_write_is_normal_tier() {
    let unretried = idempotent("", &["tests/test_pay.py::test_a"], "pay.py::charge");
    let b = bind_src(&unretried, &[PAY, PEEK, PAY_TESTS]);
    assert!(vmod021(&b, "").is_empty(), "{:?}", b.findings);
}

/// A boundary citing `ev`.
fn boundary(ev: &[&str]) -> String {
    format!(
        "grimble = \"2\";\nmodule m;\n\nnode a : foreign {{\n  clearance Public;\n}}\nnode b : trusted {{\n  clearance Public;\n}}\nflow f : a writes b {{\n  sends Public;\n  rate 1[req/s];\n}}\n/// only signed-in users reach the ledger\nboundary b1 endorse f : foreign -> trusted {{\n{}}}\n",
        verified(ev)
    )
}

// frob:tests crates/grimble-bind/src/plan.rs::boundary_shortfall
#[test]
fn every_boundary_is_critical() {
    let b = bind_src(&boundary(&[EX]), &[APP, TESTS]);
    assert_eq!(vmod021(&b, "boundary/b1").len(), 1, "{:?}", b.findings);
    let b = bind_src(&boundary(&[EX, PROP]), &[APP, TESTS]);
    assert!(vmod021(&b, "").is_empty(), "{:?}", b.findings);
    let b = bind_src(&boundary(&[]), &[APP, TESTS]);
    assert!(
        vmod021(&b, "").is_empty(),
        "no evidence is PLAN005: {:?}",
        b.findings
    );
}

// frob:tests crates/grimble-bind/src/plan.rs::report
#[test]
fn the_plan_graph_says_why_an_owner_is_critical() {
    let src = planning("critical;", &verified(&[EX, PROP]), &verified(&[EX]));
    let b = bind_src(&src, &[APP, TESTS]);
    let why = b
        .plan
        .fields
        .get("scenario/s.sc")
        .and_then(|m| m.get("plan"))
        .and_then(|p| p.get("critical"))
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned);
    assert_eq!(why.as_deref(), Some("realizes goal buy, marked critical"));
}
