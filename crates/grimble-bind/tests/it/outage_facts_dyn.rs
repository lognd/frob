//! Error facts of Python and TypeScript waypoints (`error_facts::of_waypoints`): a `raise` or
//! `throw new E(..)` is a raise fact, `hi` stays open, and nothing is ever Exact.

// frob:ticket 01MAF11S3E56MZAKYKVPR1TEYN

use gob_ir::Answer;
use gob_ir::error_flow::ErrorFacts;
use grimble_model::ModelFiles;

const WEB_PY: &str = "def pay(n):\n    if n < 0:\n        raise PaymentDeclined()\n    return n\n\ndef quiet(n):\n    return n\n\ndef opaque():\n    vendor.go()\n\ndef guarded():\n    try:\n        raise Boom()\n    except Boom:\n        pass\n\ndef twice():\n    return 1\n\ndef twice():\n    raise Boom()\n";

const WEB_TS: &str = "export function pay(n: number) {\n  if (n < 0) { throw new PaymentDeclined(); }\n  return n;\n}\n\nexport function quiet(n: number) { return n; }\n\nexport function rethrow(e: unknown) { throw e; }\n\nexport function guarded() {\n  try { throw new Boom(); } catch (x) { }\n}\n";

fn plan_model(handler: &str) -> String {
    format!(
        "grimble = \"2\";\nmodule m;\n\
system s {{\n  actor customer : human;\n  goal customer {{ attr dimension = action; buy {{ }} }}\n  step system.pay : {{ ok, declined }};\n  scenario sc satisfies customer.buy {{\n    system.pay => {{\n      ok => end ok;\n      declined => end ok;\n    }}\n  }}\n}}\n\
impl system.pay for sc {{ handler \"{handler}\"; in node web; chain {{ call c \"{handler}\" {{ PaymentDeclined => declined; }} }} }}\n\
node web : trusted {{ kind component; owns \"web/**\"; }}\n"
    )
}

fn facts_for(handler: &str) -> Vec<ErrorFacts> {
    let dir = tempfile::tempdir().unwrap();
    for (name, text) in [("web/run.py", WEB_PY), ("web/run.ts", WEB_TS)] {
        let p = dir.path().join(name);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, text).unwrap();
    }
    let mf = ModelFiles::new().with_file("design/m.grmb", plan_model(handler).into_bytes());
    let model = grimble_bind::model::load(&mf);
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
    let code = grimble_bind::code::Code::build(dir.path(), &walked.files);
    grimble_bind::error_facts::of_waypoints(dir.path(), &walked.files, &code, &model)
        .into_values()
        .collect()
}

fn lo(f: &ErrorFacts) -> Vec<String> {
    f.errors
        .lo()
        .map(|s| s.members.iter().cloned().collect())
        .unwrap_or_default()
}

// frob:tests crates/grimble-bind/src/error_facts.rs::of_waypoints
#[test]
fn a_raising_python_waypoint_carries_a_raise_fact_with_open_hi() {
    let got = facts_for("web/run.py::pay");
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(lo(&got[0]), ["PaymentDeclined"]);
    assert!(!got[0].errors.is_exact(), "{got:?}");
    assert!(got[0].errors.hi().is_some_and(|h| h.open));
    assert!(
        got[0]
            .reasons
            .iter()
            .any(|r| r == "py:raise:PaymentDeclined")
    );
}

// frob:tests crates/grimble-bind/src/error_facts.rs::of_waypoints
#[test]
fn a_python_waypoint_that_never_raises_is_not_a_vacuous_exact_empty_set() {
    let got = facts_for("web/run.py::quiet");
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(lo(&got[0]).is_empty());
    assert!(!got[0].errors.is_exact(), "an unproven body is never Exact");
    assert!(got[0].errors.hi().is_some_and(|h| h.open));
}

// frob:tests crates/grimble-bind/src/error_facts.rs::of_waypoints
#[test]
fn python_unresolved_callee_guarded_raise_and_redefinition_are_never_decided() {
    let opaque = facts_for("web/run.py::opaque");
    assert!(
        opaque[0]
            .reasons
            .iter()
            .any(|r| r.starts_with("py:unresolved-call"))
    );
    assert!(opaque[0].errors.hi().is_some_and(|h| h.open));
    let guarded = facts_for("web/run.py::guarded");
    assert!(
        lo(&guarded[0]).is_empty(),
        "a caught raise is not a must: {guarded:?}"
    );
    let twice = facts_for("web/run.py::twice");
    assert!(
        twice.iter().all(|f| f.errors == Answer::Unknown),
        "{twice:?}"
    );
}

// frob:tests crates/grimble-bind/src/error_facts.rs::of_waypoints
#[test]
fn a_throwing_typescript_waypoint_carries_a_raise_fact_with_open_hi() {
    let got = facts_for("web/run.ts::pay");
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(lo(&got[0]), ["PaymentDeclined"]);
    assert!(!got[0].errors.is_exact(), "{got:?}");
    assert!(got[0].errors.hi().is_some_and(|h| h.open));
}

// frob:tests crates/grimble-bind/src/error_facts.rs::of_waypoints
#[test]
fn typescript_unnameable_guarded_or_nonthrowing_units_are_unknown_or_undecided() {
    for unit in ["rethrow", "guarded"] {
        let got = facts_for(&format!("web/run.ts::{unit}"));
        assert_eq!(got.len(), 1, "{unit}: {got:?}");
        assert_eq!(got[0].errors, Answer::Unknown, "{unit}");
    }
    assert!(
        facts_for("web/run.ts::quiet").is_empty(),
        "no throw, no claim"
    );
    assert!(facts_for("web/run.ts::missing").is_empty());
}
