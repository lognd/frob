//! PLAN006 for `idempotent` steps: each impl owes a test that repeats the call with a shared argument.

// frob:ticket 01M9WXZ80AX255ZB5S864DVW47

use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

const PAY: (&str, &str) = (
    "pay.py",
    "def charge(order):\n    return order\n\ndef refund(order):\n    return order\n",
);

const HEAD: &str = "grimble = \"2\";\nmodule m;\n\nsystem s {\n  actor customer : human;\n  goal customer { attr dimension = action; buy; }\n  step customer.lands;\n  step system.charge idempotent;\n  scenario sc realizes customer.buy {\n    customer.lands -> system.charge -> end ok;\n    verified_by \"test_pay.py::test_a\";\n  }\n";

/// The model with `impls` after the fixed head, bound over `files`.
fn bind(impls: &str, files: &[(&str, &str)]) -> Binding {
    let src = format!("{HEAD}{impls}}}\n");
    let dir = tempfile::tempdir().expect("tempdir");
    for (rel, text) in files {
        let p = dir.path().join(rel);
        std::fs::create_dir_all(p.parent().expect("parent")).expect("mkdir");
        std::fs::write(p, text).expect("write");
    }
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).expect("walk");
    let model = ModelFiles::new().with_file("model.grmb", src.into_bytes());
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

/// One impl of `charge` for every scenario, citing `ev` (when given) as its idempotent evidence.
fn one_impl(ev: Option<&str>) -> String {
    let clause = ev.map_or(String::new(), |t| {
        format!("    verified_by \"{t}\" for idempotent;\n")
    });
    format!(
        "  impl system.charge for * {{\n    handler = \"pay.py::charge\";\n    verified_by \"test_pay.py::test_a\";\n{clause}  }}\n"
    )
}

fn fired(b: &Binding) -> Vec<&str> {
    b.findings
        .iter()
        .filter(|f| f.rule == "PLAN006" && f.message.contains("idempotent"))
        .map(|f| f.message.as_str())
        .collect()
}

fn test_file(body: &str) -> (&'static str, String) {
    (
        "tests/test_a.py",
        format!("from pay import charge, refund\n\n{body}"),
    )
}

fn run(ev: Option<&str>, body: &str) -> Vec<String> {
    let t = test_file(body);
    let pay_test = ("test_pay.py", t.1.as_str());
    let b = bind(&one_impl(ev), &[PAY, pay_test]);
    fired(&b).into_iter().map(str::to_owned).collect()
}

// frob:tests crates/grimble-bind/src/plan.rs::idempotent_obs
#[test]
fn no_idempotent_evidence_fires() {
    let hits = run(
        None,
        "def test_a():\n    charge(\"o\")\n    charge(\"o\")\n",
    );
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert!(
        hits[0].contains("no verified_by ... for idempotent"),
        "{hits:?}"
    );
}

// frob:tests crates/grimble-bind/src/plan.rs::idempotent_obs
#[test]
fn one_call_fires() {
    let hits = run(
        Some("test_pay.py::test_a"),
        "def test_a():\n    charge(\"o\")\n",
    );
    assert_eq!(hits.len(), 1, "{hits:?}");
}

// frob:tests crates/grimble-bind/src/plan.rs::idempotent_obs
#[test]
fn two_calls_with_different_arguments_fire() {
    let hits = run(
        Some("test_pay.py::test_a"),
        "def test_a():\n    charge(\"o1\")\n    charge(\"o2\")\n",
    );
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert!(hits[0].contains("shared argument"), "{hits:?}");
}

// frob:tests crates/grimble-bind/src/plan.rs::idempotent_obs
#[test]
fn two_calls_sharing_an_argument_with_an_assertion_pass() {
    let hits = run(
        Some("test_pay.py::test_a"),
        "def test_a():\n    r1 = charge(\"o\")\n    r2 = charge(\"o\")\n    assert r2 == r1\n",
    );
    assert!(hits.is_empty(), "{hits:?}");
}

// frob:tests crates/grimble-bind/src/plan.rs::idempotent_obs
#[test]
fn a_repeated_call_asserting_nothing_fires() {
    let hits = run(
        Some("test_pay.py::test_a"),
        "def test_a():\n    charge(\"o\")\n    charge(\"o\")\n",
    );
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert!(hits[0].contains("no-assertion"), "{hits:?}");
}

// frob:tests crates/grimble-bind/src/plan.rs::idempotent_obs
#[test]
fn an_assertion_on_the_first_result_only_fires() {
    let hits = run(
        Some("test_pay.py::test_a"),
        "def test_a():\n    r1 = charge(\"o\")\n    charge(\"o\")\n    assert r1 == \"o\"\n",
    );
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert!(hits[0].contains("assertion-before-second-call"), "{hits:?}");
}

// frob:tests crates/grimble-bind/src/plan.rs::idempotent_obs
#[test]
fn an_assertion_before_the_second_call_fires() {
    let hits = run(
        Some("test_pay.py::test_a"),
        "def test_a():\n    r1 = charge(\"o\")\n    assert r1 == \"o\"\n    charge(\"o\")\n",
    );
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert!(hits[0].contains("assertion-before-second-call"), "{hits:?}");
}

// frob:tests crates/grimble-bind/src/plan.rs::idempotent_obs
#[test]
fn an_assertion_on_a_state_read_after_the_second_call_passes() {
    let hits = run(
        Some("test_pay.py::test_a"),
        "def test_a():\n    charge(\"o\")\n    charge(\"o\")\n    n = refund(\"o\")\n    assert n == \"o\"\n",
    );
    assert!(hits.is_empty(), "{hits:?}");
}

// frob:tests crates/grimble-bind/src/plan.rs::idempotent_obs
#[test]
fn a_loop_of_two_counts_as_two_calls() {
    let hits = run(
        Some("test_pay.py::test_a"),
        "def test_a():\n    for _ in range(2):\n        r = charge(\"o\")\n    assert r == \"o\"\n",
    );
    assert!(hits.is_empty(), "{hits:?}");
}

// frob:tests crates/grimble-bind/src/plan.rs::idempotent_obs
#[test]
fn a_loop_of_one_does_not() {
    let hits = run(
        Some("test_pay.py::test_a"),
        "def test_a():\n    for _ in range(1):\n        r = charge(\"o\")\n    assert r == \"o\"\n",
    );
    assert_eq!(hits.len(), 1, "{hits:?}");
}

// frob:tests crates/grimble-bind/src/plan.rs::idempotent_obs
#[test]
fn a_loop_variable_in_the_arguments_does_not_share_a_binding() {
    let hits = run(
        Some("test_pay.py::test_a"),
        "def test_a():\n    for i in range(2):\n        r = charge(i)\n    assert r == 1\n",
    );
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert!(hits[0].contains("loop variable"), "{hits:?}");
}

// frob:tests crates/grimble-bind/src/plan.rs::idempotent_obs
#[test]
fn an_argument_reassigned_between_the_calls_fires() {
    let hits = run(
        Some("test_pay.py::test_a"),
        "def test_a():\n    o = 1\n    charge(o)\n    o = 2\n    r = charge(o)\n    assert r == 2\n",
    );
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert!(hits[0].contains("modified-between-calls"), "{hits:?}");
}

// frob:tests crates/grimble-bind/src/plan.rs::idempotent_obs
#[test]
fn a_same_file_assertion_helper_after_the_second_call_counts() {
    let hits = run(
        Some("test_pay.py::test_a"),
        "def check(v):\n    assert v == \"o\"\n\ndef test_a():\n    charge(\"o\")\n    r = charge(\"o\")\n    check(r)\n",
    );
    assert!(hits.is_empty(), "{hits:?}");
}

// frob:tests crates/grimble-bind/src/plan.rs::idempotent_obs
#[test]
fn a_property_test_with_a_constant_strategy_fires() {
    let hits = run(
        Some("test_pay.py::test_a"),
        "@given(st.just(\"o\"))\ndef test_a(o):\n    charge(o)\n    r = charge(o)\n    assert r == o\n",
    );
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert!(hits[0].contains("constant-strategy"), "{hits:?}");
}

// frob:tests crates/grimble-bind/src/plan.rs::idempotent_obs
#[test]
fn a_property_test_whose_generated_value_feeds_both_calls_passes() {
    let hits = run(
        Some("test_pay.py::test_a"),
        "@given(st.text())\ndef test_a(o):\n    charge(o)\n    r = charge(o)\n    assert r == o\n",
    );
    assert!(hits.is_empty(), "{hits:?}");
}

// frob:tests crates/grimble-bind/src/plan.rs::idempotent_obs
#[test]
fn a_property_test_that_ignores_its_generated_value_fires() {
    let hits = run(
        Some("test_pay.py::test_a"),
        "@given(st.text())\ndef test_a(o):\n    charge(\"x\")\n    r = charge(\"x\")\n    assert r == \"x\"\n",
    );
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert!(hits[0].contains("generated-input-unused"), "{hits:?}");
}

// frob:tests crates/grimble-bind/src/plan.rs::idempotent_obs
#[test]
fn with_two_impls_the_unevidenced_one_fires() {
    let t = test_file(
        "def test_a():\n    r = charge(\"o\")\n    assert charge(\"o\") == r\n    refund(\"o\")\n",
    );
    let pay_test = ("test_pay.py", t.1.as_str());
    let second = "  impl system.charge for sc {\n    handler = \"pay.py::refund\";\n    verified_by \"test_pay.py::test_a\";\n  }\n";
    let impls = format!("{}{second}", one_impl(Some("test_pay.py::test_a")));
    let b = bind(&impls, &[PAY, pay_test]);
    let hits = fired(&b);
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert!(
        hits[0].contains("no verified_by ... for idempotent"),
        "{hits:?}"
    );
}

/// The evidence items the plan graph carries for the impl of `charge`.
fn items(body: &str) -> Vec<serde_json::Value> {
    let t = test_file(body);
    let pay_test = ("test_pay.py", t.1.as_str());
    let b = bind(&one_impl(Some("test_pay.py::test_a")), &[PAY, pay_test]);
    b.plan
        .fields
        .iter()
        .filter(|(a, _)| a.starts_with("impl/"))
        .filter_map(|(_, m)| m.get("plan")?.get("evidence"))
        .filter_map(|v| v.as_array())
        .flatten()
        .filter(|v| v["for"] == "idempotent")
        .cloned()
        .collect()
}

// frob:tests crates/grimble-bind/src/plan.rs::evidence_items
#[test]
fn a_plain_cited_test_carries_its_kind_and_assertion_site() {
    let plain = items("def test_a():\n    r = charge(\"o\")\n    assert charge(\"o\") == r\n");
    assert_eq!(plain.len(), 1, "{plain:?}");
    assert_eq!(plain[0]["kind"], "test");
    assert_eq!(plain[0]["asserts"], "yes");
    assert_eq!(plain[0]["assertion_sites"][0], "test_pay.py:5", "{plain:?}");
    assert_eq!(plain[0]["via_helper"], false);
}

// frob:tests crates/grimble-bind/src/plan.rs::evidence_items
#[test]
fn a_property_test_carries_the_property_kind() {
    let prop = items("@given(st.text())\ndef test_a(o):\n    charge(o)\n    assert charge(o)\n");
    assert_eq!(prop[0]["kind"], "property", "{prop:?}");
}

// frob:tests crates/grimble-bind/src/plan.rs::evidence_items
#[test]
fn a_test_without_an_assertion_carries_asserts_no() {
    let none = items("def test_a():\n    charge(\"o\")\n");
    assert_eq!(none[0]["asserts"], "no", "{none:?}");
}

// frob:tests crates/grimble-bind/src/plan.rs::evidence_items
#[test]
fn a_helper_assertion_is_marked_and_named() {
    let helper = items("def check(v):\n    assert v\n\ndef test_a():\n    check(charge(\"o\"))\n");
    assert_eq!(helper[0]["via_helper"], true, "{helper:?}");
    assert_eq!(
        helper[0]["assertion_sites"][0], "test_pay.py::check",
        "{helper:?}"
    );
}

// frob:tests crates/grimble-bind/src/plan.rs::evidence_items
#[test]
fn an_xfail_cited_test_carries_its_skip_marker_and_unxfailing_removes_it() {
    let marked = items(
        "@pytest.mark.xfail(reason=\"flaky on CI\")\ndef test_a():\n    r = charge(\"o\")\n    assert charge(\"o\") == r\n",
    );
    assert_eq!(marked[0]["skip"]["source"], "xfail", "{marked:?}");
    assert_eq!(marked[0]["skip"]["reason"], "flaky on CI");
    let plain = items("def test_a():\n    r = charge(\"o\")\n    assert charge(\"o\") == r\n");
    assert!(plain[0].get("skip").is_none(), "{plain:?}");
}
