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
fn two_calls_sharing_an_argument_pass() {
    let hits = run(
        Some("test_pay.py::test_a"),
        "def test_a():\n    charge(\"o\")\n    charge(\"o\")\n",
    );
    assert!(hits.is_empty(), "{hits:?}");
}

// frob:tests crates/grimble-bind/src/plan.rs::idempotent_obs
#[test]
fn with_two_impls_the_unevidenced_one_fires() {
    let t = test_file("def test_a():\n    charge(\"o\")\n    charge(\"o\")\n    refund(\"o\")\n");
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
