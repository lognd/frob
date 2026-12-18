//! Language v3 rules: actor `never uses`, goal `survives`, terminal evidence, arm evidence on the impl.

// frob:ticket 01MA2YSQ96ZE0F34N962ZQWXDT
use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

fn bind_with(src: &str, composition: bool) -> Binding {
    let dir = tempfile::tempdir().expect("tempdir");
    for (rel, text) in [
        ("app.py", "def run(n):\n    return n\n"),
        (
            "tests/test_a.py",
            "from app import run\n\n\ndef test_a():\n    assert run(1) == 1\n",
        ),
    ] {
        let p = dir.path().join(rel);
        std::fs::create_dir_all(p.parent().expect("parent")).expect("mkdir");
        std::fs::write(p, text).expect("write");
    }
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).expect("walk");
    let model = ModelFiles::new()
        .with_composition(composition)
        .with_file("model.grmb", src.as_bytes().to_vec());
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

fn rules(b: &Binding, id: &str) -> usize {
    b.findings.iter().filter(|f| f.rule == id).count()
}

fn wrap(body: &str) -> String {
    format!("grimble = \"2\";\nmodule m;\n\nsystem s {{\n{body}}}\n")
}

const NEVER: &str = "  actor customer : human { never uses system.pay; }\n  goal customer { attr dimension = action; buy; }\n  step customer.lands;\n  step system.pay;\n";

// frob:tests crates/grimble-bind/src/plan/v3.rs::never_uses_obs
#[test]
fn a_triggered_scenario_using_a_forbidden_step_fires_plan071() {
    let bad = wrap(&format!(
        "{NEVER}  scenario sc satisfies customer.buy {{ customer.lands -> system.pay -> end ok; }}\n"
    ));
    assert_eq!(rules(&bind_with(&bad, true), "PLAN071"), 1);
}

// frob:tests crates/grimble-bind/src/plan/v3.rs::never_uses_obs
#[test]
fn a_triggered_scenario_avoiding_the_forbidden_step_is_quiet() {
    let ok = wrap(&format!(
        "{NEVER}  scenario sc satisfies customer.buy {{ customer.lands -> end ok; }}\n"
    ));
    assert_eq!(rules(&bind_with(&ok, true), "PLAN071"), 0);
}

// frob:tests crates/grimble-bind/src/plan/v3.rs::never_uses_obs
#[test]
fn an_unresolved_never_uses_or_survives_ref_fires_plan073() {
    let src = wrap(
        "  actor customer : human { never uses system.nothing; }\n  goal customer { attr dimension = action; buy { survives nobody; } }\n  step customer.lands;\n  scenario sc satisfies customer.buy { customer.lands -> end ok; }\n",
    );
    let b = bind_with(&src, true);
    assert!(rules(&b, "PLAN073") >= 1, "{:?}", b.findings);
}

// frob:ticket 01MA3P03QZT2BR5RHHYAQGF7X2
const TOP: &str = "  actor customer : human;\n  never customer uses system.pay;\n  goal customer { attr dimension = action; buy; }\n  step customer.lands;\n  step system.pay;\n";

// frob:ticket 01MA3P03QZT2BR5RHHYAQGF7X2
// frob:tests crates/grimble-bind/src/plan/v3.rs::never_uses_obs
#[test]
fn a_top_level_never_uses_fires_plan071_when_a_scenario_uses_it() {
    let bad = wrap(&format!(
        "{TOP}  scenario sc satisfies customer.buy {{ customer.lands -> system.pay -> end ok; }}\n"
    ));
    assert_eq!(rules(&bind_with(&bad, true), "PLAN071"), 1);
}

// frob:ticket 01MA3P03QZT2BR5RHHYAQGF7X2
// frob:tests crates/grimble-bind/src/plan/v3.rs::never_uses_obs
#[test]
fn a_top_level_never_uses_is_quiet_when_avoided() {
    let ok = wrap(&format!(
        "{TOP}  scenario sc satisfies customer.buy {{ customer.lands -> end ok; }}\n"
    ));
    assert_eq!(rules(&bind_with(&ok, true), "PLAN071"), 0);
}

// frob:ticket 01MA3P03QZT2BR5RHHYAQGF7X2
// frob:tests crates/grimble-bind/src/plan/v3.rs::never_uses_obs
#[test]
fn a_top_level_never_uses_naming_no_step_fails_closed() {
    let step = wrap(
        "  actor customer : human;\n  never customer uses system.nothing;\n  goal customer { attr dimension = action; buy; }\n  step customer.lands;\n  scenario sc satisfies customer.buy { customer.lands -> end ok; }\n",
    );
    assert_eq!(rules(&bind_with(&step, true), "PLAN073"), 1);
}

// frob:ticket 01MA3P03QZT2BR5RHHYAQGF7X2
// frob:tests crates/grimble-bind/src/plan/v3.rs::path_steps
#[test]
fn an_unknown_include_leaves_never_uses_unresolved() {
    let src = wrap(&format!(
        "{TOP}  scenario sc satisfies customer.buy {{ customer.lands -> include ghost -> end ok; }}\n"
    ));
    let b = bind_with(&src, true);
    let hit = b
        .findings
        .iter()
        .find(|f| f.rule == "PLAN071")
        .unwrap_or_else(|| panic!("{:?}", b.findings));
    assert!(hit.reason.is_some(), "{hit:?}");
    assert!(hit.message.contains("resolves to nothing"), "{hit:?}");
}

const TERM: &str = "  actor customer : human;\n  goal customer { attr dimension = action; buy; }\n  step customer.lands;\n  step system.flaky : { ok, bad };\n";

// frob:tests crates/grimble-bind/src/plan.rs::counts_own_evidence
#[test]
fn evidence_only_on_an_err_terminal_does_not_satisfy_plan005() {
    let src = wrap(&format!(
        "{TERM}  scenario sc satisfies customer.buy fails with {{ bad }} {{\n    customer.lands -> system.flaky -!> end ok;\n    handle {{ bad -> end err(bad) verified_by \"t.py::bad\"; }}\n  }}\n"
    ));
    let b = bind_with(&src, true);
    assert!(
        b.findings
            .iter()
            .any(|f| f.rule == "PLAN005" && f.anchor.ends_with("scenario/s.sc")),
        "{:?}",
        b.findings
    );
}

// frob:tests crates/grimble-bind/src/plan.rs::counts_own_evidence
#[test]
fn evidence_on_the_end_ok_terminal_satisfies_plan005() {
    let src = wrap(&format!(
        "{TERM}  scenario sc satisfies customer.buy fails with {{ bad }} {{\n    customer.lands -> system.flaky -!> end ok verified_by \"tests/test_a.py::test_a\";\n    handle {{ bad -> end err(bad); }}\n  }}\n"
    ));
    let b = bind_with(&src, true);
    assert!(
        !b.findings
            .iter()
            .any(|f| f.rule == "PLAN005" && f.anchor.ends_with("scenario/s.sc")),
        "{:?}",
        b.findings
    );
}

// frob:tests crates/grimble-bind/src/plan/v3.rs::leaf_obs
#[test]
fn composition_off_makes_a_failing_leaf_owe_evidence() {
    let plain = wrap(&format!(
        "{TERM}  scenario sc satisfies customer.buy fails with {{ bad }} {{\n    customer.lands -> system.flaky -!> end ok verified_by \"tests/test_a.py::test_a\";\n    handle {{ bad -> end err(bad); }}\n  }}\n"
    ));
    assert_eq!(rules(&bind_with(&plain, true), "PLAN072"), 0);
    assert_eq!(rules(&bind_with(&plain, false), "PLAN072"), 1);
}

// frob:tests crates/grimble-bind/src/plan/v3.rs::leaf_obs
#[test]
fn a_critical_scenario_makes_a_failing_leaf_owe_evidence() {
    let crit = wrap(&format!(
        "{TERM}  scenario sc satisfies customer.buy fails with {{ bad }} {{\n    critical;\n    customer.lands -> system.flaky -!> end ok verified_by \"tests/test_a.py::test_a\";\n    handle {{ bad -> end err(bad); }}\n  }}\n"
    ));
    assert_eq!(rules(&bind_with(&crit, true), "PLAN072"), 1);
}

// frob:tests crates/grimble-bind/src/plan/v3.rs::impl_arm_obs
#[test]
fn old_files_without_terminal_evidence_raise_no_v3_findings() {
    let src = wrap(&format!(
        "{TERM}  scenario sc satisfies customer.buy fails with {{ bad }} {{\n    customer.lands -> system.flaky -!> end ok;\n    handle {{ bad -> end err(bad); }}\n  }}\n"
    ));
    let b = bind_with(&src, false);
    for id in ["PLAN071", "PLAN072", "PLAN073"] {
        assert_eq!(rules(&b, id), 0, "{id}");
    }
}

// frob:tests crates/grimble-bind/src/plan/v3.rs::impl_arm_obs
#[test]
fn arm_evidence_on_the_impl_moves_plan006_from_the_scenario_to_the_impl() {
    let src = wrap(&format!(
        "{TERM}  scenario sc satisfies customer.buy fails with {{ bad }} {{\n    customer.lands -> system.flaky -!> end ok;\n    handle {{ bad -> end err(bad); }}\n  }}\n  impl system.flaky for * {{\n    handler \"app.py::run\";\n    verified_by \"tests/test_a.py::test_a\" for system.flaky.ok;\n  }}\n"
    ));
    let b = bind_with(&src, true);
    let hits: Vec<_> = b.findings.iter().filter(|f| f.rule == "PLAN006").collect();
    assert!(
        hits.iter().all(|f| !f.anchor.ends_with("scenario/s.sc")),
        "{hits:?}"
    );
    assert!(hits.iter().any(|f| f.message.contains("bad")), "{hits:?}");
}
