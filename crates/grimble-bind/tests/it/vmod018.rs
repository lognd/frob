//! VMOD018: a test cited as evidence of an impl must reach the unit the impl binds (`[grimble] reach = "component"`).

// frob:ticket 01MA229YD4XYRCH68AG3B2K7NV

use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

const MODEL: &str = "grimble = \"2\";\nmodule m;\n\nsystem s { title \"S\"; }\nactor customer : human;\ngoal customer { attr dimension = action; buy; }\nstep customer.lands;\nscenario sc satisfies customer.buy { customer.lands -> end ok; verified_by \"tests/test_w.py::test_run\"; }\nimpl customer.lands for sc { handler \"work.py::run\"; verified_by \"tests/test_w.py::TEST\"; }\n";

const WORK: (&str, &str) = (
    "work.py",
    "def run():\n    return 1\n\n\ndef other():\n    return 2\n",
);

/// The model citing `test`, bound over `files` with component reach `on`.
fn bind(test: &str, tests: &str, on: bool, extra: &[(&str, &str)]) -> Binding {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut files = vec![WORK, ("tests/test_w.py", tests)];
    files.extend_from_slice(extra);
    for (rel, text) in files {
        let p = dir.path().join(rel);
        std::fs::create_dir_all(p.parent().expect("parent")).expect("mkdir");
        std::fs::write(p, text).expect("write");
    }
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).expect("walk");
    let model = ModelFiles::new()
        .with_component_reach(on)
        .with_file("model.grmb", MODEL.replace("TEST", test).into_bytes());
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

/// `(severity is error, message)` of each VMOD018 finding.
fn hits(b: &Binding) -> Vec<(bool, String)> {
    b.findings
        .iter()
        .filter(|f| f.rule == "VMOD018")
        .map(|f| (f.reason.is_none(), f.message.clone()))
        .collect()
}

const CALLS: &str = "from work import run\n\n\ndef test_run():\n    assert run() == 1\n\n\ndef test_other():\n    assert 1 == 1\n";

// frob:tests crates/grimble-bind/src/plan.rs::component_obs
#[test]
fn a_test_that_calls_nothing_of_the_unit_is_a_decided_error() {
    let h = hits(&bind("test_other", CALLS, true, &[]));
    assert_eq!(h.len(), 1, "{h:?}");
    assert!(h[0].0, "decided, not Unresolved: {h:?}");
    assert!(h[0].1.contains("does not reach"), "{h:?}");
}

// frob:tests crates/grimble-bind/src/plan.rs::component_obs
#[test]
fn a_test_that_calls_the_unit_is_clean() {
    assert!(hits(&bind("test_run", CALLS, true, &[])).is_empty());
}

// frob:tests crates/grimble-bind/src/plan.rs::component_obs
#[test]
fn a_call_through_a_helper_in_test_code_counts() {
    let t = "from work import run\n\n\ndef go():\n    return run()\n\n\ndef test_run():\n    assert go() == 1\n";
    let h = hits(&bind("test_run", t, true, &[]));
    assert!(h.is_empty(), "{h:?}");
}

// frob:tests crates/grimble-bind/src/plan.rs::component_obs
#[test]
fn a_helper_import_the_graph_cannot_resolve_is_unresolved_not_a_miss() {
    let t = "from helpers import go\n\n\ndef test_run():\n    assert go() == 1\n";
    let helper = (
        "tests/helpers.py",
        "from work import run\n\n\ndef go():\n    return run()\n",
    );
    let h = hits(&bind("test_run", t, true, &[helper]));
    assert_eq!(h.len(), 1, "{h:?}");
    assert!(!h[0].0, "Unresolved, not an Error: {h:?}");
}

// frob:tests crates/grimble-bind/src/plan.rs::component_obs
#[test]
fn a_call_through_product_code_counts() {
    let t = "from svc import go\n\n\ndef test_run():\n    assert go() == 1\n";
    let svc = (
        "svc.py",
        "from work import run\n\n\ndef go():\n    return run()\n",
    );
    assert!(hits(&bind("test_run", t, true, &[svc])).is_empty());
}

// frob:tests crates/grimble-bind/src/plan.rs::component_obs
#[test]
fn a_call_the_walk_cannot_place_is_unresolved_never_a_pass() {
    let t =
        "import work\n\n\ndef test_run():\n    f = getattr(work, \"run\")\n    assert f() == 1\n";
    let h = hits(&bind("test_run", t, true, &[]));
    assert_eq!(h.len(), 1, "{h:?}");
    assert!(!h[0].0, "Unresolved, not an Error: {h:?}");
}

// frob:tests crates/grimble-bind/src/plan.rs::component_obs
#[test]
fn the_rule_is_off_unless_reach_is_component() {
    assert!(hits(&bind("test_other", CALLS, false, &[])).is_empty());
}

const PATCH_HEAD: &str = "from unittest.mock import patch\nfrom work import run\n\n\n";

// frob:ticket 01M9X0DQAW4HENKNPCQ3R8B4VP
// frob:tests crates/grimble-bind/src/evidence/reach.rs::unmocked
#[test]
fn a_decorator_patch_of_the_unit_is_a_decided_miss() {
    let t = format!(
        "{PATCH_HEAD}@patch(\"work.run\")\ndef test_run(m):\n    m.return_value = 1\n    assert run() == 1\n"
    );
    let h = hits(&bind("test_run", &t, true, &[]));
    assert_eq!(h.len(), 1, "{h:?}");
    assert!(h[0].0, "decided, not Unresolved: {h:?}");
    assert!(
        h[0].1.contains("mocked") && h[0].1.contains("patches `work.run`"),
        "{h:?}"
    );
}

// frob:ticket 01M9X0DQAW4HENKNPCQ3R8B4VP
// frob:tests crates/grimble-bind/src/evidence/reach.rs::unmocked
#[test]
fn a_monkeypatch_in_the_body_names_its_line() {
    let t = "from work import run\n\n\ndef test_run(monkeypatch):\n    monkeypatch.setattr(\"work.run\", lambda: 1)\n    assert run() == 1\n";
    let h = hits(&bind("test_run", t, true, &[]));
    assert_eq!(h.len(), 1, "{h:?}");
    assert!(h[0].0 && h[0].1.contains("at line 5"), "{h:?}");
}

// frob:ticket 01M9X0DQAW4HENKNPCQ3R8B4VP
// frob:tests crates/grimble-bind/src/evidence/reach.rs::unmocked
#[test]
fn a_patch_of_another_unit_is_not_a_mock_of_this_one() {
    let other =
        format!("{PATCH_HEAD}@patch(\"work.other\")\ndef test_run(m):\n    assert run() == 1\n");
    assert!(hits(&bind("test_run", &other, true, &[])).is_empty());
}

/// The reason code of the one VMOD018 finding, `None` when decided.
fn reason_of(b: &Binding) -> Option<&'static str> {
    let f: Vec<_> = b.findings.iter().filter(|f| f.rule == "VMOD018").collect();
    assert_eq!(f.len(), 1, "{f:?}");
    f[0].reason.map(grimble_bind::Reason::code)
}

// frob:ticket 01M9X0DQAW4HENKNPCQ3R8B4VP
// frob:tests crates/grimble-bind/src/evidence/reach.rs::unmocked
#[test]
fn a_with_block_patch_of_the_unit_is_a_decided_miss() {
    let with = format!(
        "{PATCH_HEAD}def test_run():\n    with patch(\"work.run\"):\n        pass\n    assert run() == 1\n"
    );
    let h = hits(&bind("test_run", &with, true, &[]));
    assert_eq!(h.len(), 1, "{h:?}");
    assert!(
        h[0].0 && h[0].1.contains("mocked") && h[0].1.contains("at line 6"),
        "{h:?}"
    );
}

// frob:ticket 01M9X0DQAW4HENKNPCQ3R8B4VP
// frob:tests crates/grimble-bind/src/evidence/reach.rs::unmocked
#[test]
fn a_with_block_patch_of_another_unit_is_clean() {
    let with = format!(
        "{PATCH_HEAD}def test_run():\n    with patch(\"work.other\"):\n        pass\n    assert run() == 1\n"
    );
    assert!(hits(&bind("test_run", &with, true, &[])).is_empty());
}

// frob:ticket 01M9X0DQAW4HENKNPCQ3R8B4VP
// frob:tests crates/grimble-bind/src/evidence/reach.rs::unmocked
#[test]
fn patch_object_of_the_module_and_unit_is_a_decided_miss() {
    let t = "import work\nfrom unittest.mock import patch\n\n\ndef test_run():\n    with patch.object(work, \"run\", return_value=1):\n        assert work.run() == 1\n";
    let h = hits(&bind("test_run", t, true, &[]));
    assert_eq!(h.len(), 1, "{h:?}");
    assert!(h[0].0 && h[0].1.contains("patches `work.run`"), "{h:?}");
}

// frob:ticket 01M9X0DQAW4HENKNPCQ3R8B4VP
// frob:tests crates/grimble-bind/src/evidence/reach.rs::unmocked
#[test]
fn patch_object_of_another_attribute_is_clean() {
    let t = "import work\nfrom unittest.mock import patch\n\n\ndef test_run():\n    with patch.object(work, \"other\", return_value=1):\n        assert work.run() == 1\n";
    assert!(hits(&bind("test_run", t, true, &[])).is_empty());
}

// frob:ticket 01M9X0DQAW4HENKNPCQ3R8B4VP
// frob:tests crates/grimble-bind/src/evidence/reach.rs::unmocked
#[test]
fn patch_object_of_an_unresolved_owner_is_patch_opaque() {
    let t = "import work\nfrom unittest.mock import patch\n\n\ndef test_run(thing):\n    with patch.object(thing, \"run\", return_value=1):\n        assert work.run() == 1\n";
    let b = bind("test_run", t, true, &[]);
    assert_eq!(reason_of(&b), Some("patch-opaque"));
    assert!(hits(&b)[0].1.contains("patch-opaque"), "{:?}", hits(&b));
}

// frob:ticket 01M9X0DQAW4HENKNPCQ3R8B4VP
// frob:tests crates/grimble-bind/src/evidence/reach.rs::unmocked
#[test]
fn a_computed_patch_target_is_patch_opaque_never_clean() {
    for call in [
        "patch(name)",
        "patch(f\"work.{name}\")",
        "patch(\"work.\" + name)",
    ] {
        let t = format!(
            "{PATCH_HEAD}def test_run():\n    name = \"x\"\n    with {call}:\n        pass\n    assert run() == 1\n"
        );
        let b = bind("test_run", &t, true, &[]);
        assert_eq!(reason_of(&b), Some("patch-opaque"), "{call}");
    }
}

// frob:ticket 01M9X0DQAW4HENKNPCQ3R8B4VP
// frob:tests crates/grimble-bind/src/evidence/reach.rs::unmocked
#[test]
fn a_computed_monkeypatch_target_is_patch_opaque_and_a_literal_other_is_clean() {
    let opaque = "from work import run\n\n\ndef test_run(monkeypatch, target):\n    monkeypatch.setattr(target, lambda: 1)\n    assert run() == 1\n";
    assert_eq!(
        reason_of(&bind("test_run", opaque, true, &[])),
        Some("patch-opaque")
    );
    let honest = "import os\nfrom work import run\n\n\ndef test_run(monkeypatch):\n    monkeypatch.setattr(os, \"getcwd\", lambda: \"/\")\n    assert run() == 1\n";
    assert!(hits(&bind("test_run", honest, true, &[])).is_empty());
}

/// A system and a scenario `on_fault` citing `fault`; the impl cites `test_run`, which reaches its unit.
fn bind_fault(fault: &str, on: bool) -> Binding {
    let src = format!(
        "grimble = \"2\";\nmodule m;\n\nsystem s {{\n  on_fault propagate {{ verified_by \"{fault}\"; }}\n  actor customer : human;\n  goal customer {{ attr dimension = action; buy; }}\n  step customer.lands;\n  scenario sc satisfies customer.buy {{\n    customer.lands -> end ok;\n    verified_by \"tests/test_w.py::test_run\";\n    on_fault terminate {{ verified_by \"{fault}\"; }}\n  }}\n  impl customer.lands for sc {{ handler \"work.py::run\"; verified_by \"tests/test_w.py::test_run\"; }}\n}}\n"
    );
    let dir = tempfile::tempdir().expect("tempdir");
    for (rel, text) in [WORK, ("tests/test_w.py", CALLS)] {
        let p = dir.path().join(rel);
        std::fs::create_dir_all(p.parent().expect("parent")).expect("mkdir");
        std::fs::write(p, text).expect("write");
    }
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).expect("walk");
    let model = ModelFiles::new()
        .with_component_reach(on)
        .with_file("model.grmb", src.into_bytes());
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

fn count_rule(b: &Binding, rule: &str) -> usize {
    b.findings.iter().filter(|f| f.rule == rule).count()
}

// frob:ticket 01MBAJKG7HPPP5FAC672WRCETM
// frob:tests crates/grimble-bind/src/plan.rs::component_obs
#[test]
fn a_test_cited_only_in_an_on_fault_body_that_reaches_nothing_is_not_vmod018() {
    for on in [true, false] {
        let b = bind_fault("tests/test_w.py::test_other", on);
        assert_eq!(count_rule(&b, "VMOD018"), 0, "reach={on}: {:?}", b.findings);
        assert_eq!(count_rule(&b, "VMOD014"), 0, "reach={on}: {:?}", b.findings);
    }
}

// frob:ticket 01MBAJKG7HPPP5FAC672WRCETM
// frob:tests crates/grimble-bind/src/plan.rs::not_evidence_obs
#[test]
fn a_non_test_cited_in_an_on_fault_body_is_vmod014_and_still_not_vmod018() {
    let b = bind_fault("work.py::run", true);
    assert_eq!(count_rule(&b, "VMOD014"), 2, "{:?}", b.findings);
    assert_eq!(count_rule(&b, "VMOD018"), 0, "{:?}", b.findings);
}
