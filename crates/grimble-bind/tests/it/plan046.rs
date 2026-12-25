//! PLAN046: a unit a `handler` realization binds must be called by something running, not only by tests.

// frob:ticket 01MANDD60S3YV5MGEMSADX2JZT

use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

const MODEL: &str = "grimble = \"2\";\nmodule m;\n\nsystem s { title \"S\"; }\nactor ops : human;\ngoal ops { attr dimension = action; clean; }\nstep ops.purges;\nscenario sc satisfies ops.clean { ops.purges -> end ok; verified_by \"tests/test_p.py::test_run\"; }\nimpl ops.purges for sc { BODY }\n";

const BODY: &str =
    "handler \"jobs/purge.py::old_accounts\"; verified_by \"tests/test_p.py::test_run\";";

const TEST: &str =
    "from jobs.purge import old_accounts\n\n\ndef test_run():\n    assert old_accounts() == 1\n";

fn bind(body: &str, files: &[(&str, &str)]) -> Binding {
    let dir = tempfile::tempdir().expect("tempdir");
    for (rel, text) in files {
        let p = dir.path().join(rel);
        std::fs::create_dir_all(p.parent().expect("parent")).expect("mkdir");
        std::fs::write(p, text).expect("write");
    }
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).expect("walk");
    let model = ModelFiles::new().with_file("model.grmb", MODEL.replace("BODY", body).into_bytes());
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

/// `(is an Error, message)` of each PLAN046 finding.
fn hits(b: &Binding) -> Vec<(bool, String)> {
    b.findings
        .iter()
        .filter(|f| f.rule == "PLAN046")
        .map(|f| (f.reason.is_none(), f.message.clone()))
        .collect()
}

fn with(purge: &str, extra: &[(&'static str, &'static str)]) -> Vec<(&'static str, String)> {
    let mut v = vec![
        ("tests/test_p.py", TEST.to_owned()),
        ("jobs/purge.py", purge.to_owned()),
    ];
    v.extend(extra.iter().map(|(a, b)| (*a, (*b).to_owned())));
    v
}

fn run(body: &str, purge: &str, extra: &[(&'static str, &'static str)]) -> Vec<(bool, String)> {
    let owned = with(purge, extra);
    let files: Vec<(&str, &str)> = owned.iter().map(|(a, b)| (*a, b.as_str())).collect();
    hits(&bind(body, &files))
}

const PURGE: &str = "def old_accounts():\n    return 1\n";

// frob:tests crates/grimble-bind/src/plan.rs::unreached_obs
#[test]
fn a_unit_only_tests_call_is_a_decided_error_that_says_what_to_write() {
    let h = run(BODY, PURGE, &[]);
    assert_eq!(h.len(), 1, "{h:?}");
    assert!(h[0].0, "decided: {h:?}");
    assert!(h[0].1.contains("only tests call it"), "{h:?}");
    assert!(h[0].1.contains("sorry ticket="), "{h:?}");
    assert!(h[0].1.contains("accept"), "{h:?}");
}

// frob:tests crates/grimble-bind/src/plan.rs::unreached_obs
#[test]
fn a_unit_a_product_unit_calls_is_silent() {
    let night = (
        "jobs/night.py",
        "from jobs.purge import old_accounts\n\n\ndef nightly():\n    return old_accounts()\n",
    );
    assert!(run(BODY, PURGE, &[night]).is_empty());
}

// frob:tests crates/grimble-bind/src/plan.rs::unreached_obs
#[test]
fn a_decorated_unit_is_unresolved_not_an_error() {
    let h = run(BODY, "@task\ndef old_accounts():\n    return 1\n", &[]);
    assert_eq!(h.len(), 1, "{h:?}");
    assert!(!h[0].0, "Unresolved: {h:?}");
}

// frob:tests crates/grimble-bind/src/plan.rs::unreached_obs
#[test]
fn a_call_the_graph_cannot_resolve_is_unresolved_not_an_error() {
    let dynamic = (
        "jobs/night.py",
        "def nightly(registry):\n    return registry.old_accounts()\n",
    );
    let h = run(BODY, PURGE, &[dynamic]);
    assert_eq!(h.len(), 1, "{h:?}");
    assert!(!h[0].0, "Unresolved: {h:?}");
}

// frob:tests crates/grimble-bind/src/plan.rs::unreached_obs
#[test]
fn a_sorry_impl_and_a_file_binding_are_not_judged() {
    let sorry = "handler \"jobs/purge.py::old_accounts\"; sorry ticket=\"01MB0000000000000000000003\" because=\"no timer yet\";";
    assert!(run(sorry, PURGE, &[]).is_empty());
    let file = "handler \"jobs/purge.py\"; verified_by \"tests/test_p.py::test_run\";";
    assert!(run(file, PURGE, &[]).is_empty());
}
