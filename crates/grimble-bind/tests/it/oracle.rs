//! VMOD018 over a differential runner: its oracle must be reached by the runner and independent of what it
//! compares (`[[evidence.runner]]` `oracle`/`compares`, `[evidence] shared`; evidence-strength.md 4.2).

// frob:ticket 01M9X0DR2MYFTZ6NM2JFKPF7ZV
// frob:ticket 01MB7WEV3X2WGCKND55BYETGBD

use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

const MODEL: &str = "grimble = \"2\";\nmodule m;\n\nsystem s { title \"S\"; }\nactor customer : human;\ngoal customer { attr dimension = action; buy; }\nstep customer.lands;\nscenario sc satisfies customer.buy { customer.lands -> end ok; verified_by \"tests/test_w.py::test_run\"; }\nimpl customer.lands for sc { handler \"subject.py::parse\"; verified_by \"cases/a\"; }\n";

const RUNNER: &str = "[[evidence.runner]]\ncases = \"cases/**/expect.toml\"\nunit = \"tests/diff.py::agrees\"\noracle = \"oracle.py::parse\"\ncompares = \"subject.py::parse\"\n";

const CALLS_BOTH: &str = "import oracle\nimport subject\n\n\ndef agrees():\n    assert oracle.parse() == subject.parse()\n";
const CALLS_ONE: &str = "import subject\n\n\ndef agrees():\n    assert subject.parse() == 1\n";
const USES_COMMON: &str = "import common\n\n\ndef parse():\n    return common.helper()\n";
const STANDS_ALONE: &str = "def parse():\n    return 1\n";

/// The VMOD018 findings of the model bound over a repository with the given oracle, subject and runner
/// source and `grimble.toml` text, with component reach `on`.
fn findings(
    (oracle, subject, runner): (&str, &str, &str),
    toml: &str,
    on: bool,
) -> Vec<(bool, String)> {
    rule_findings(
        (oracle, subject, runner),
        toml,
        on,
        (MODEL, "VMOD018", "differential"),
    )
}

/// The `rule` findings whose message contains `word`, over the same repository bound from `model`.
fn rule_findings(
    (oracle, subject, runner): (&str, &str, &str),
    toml: &str,
    on: bool,
    (model, rule, word): (&str, &str, &str),
) -> Vec<(bool, String)> {
    let dir = tempfile::tempdir().expect("tempdir");
    let files = [
        ("work.py", "def run():\n    return 1\n"),
        ("tests/test_w.py", "def test_run():\n    assert 1 == 1\n"),
        ("cases/a/expect.toml", "op = \"x\"\n"),
        ("common.py", "def helper():\n    return 1\n"),
        ("oracle.py", oracle),
        ("subject.py", subject),
        ("tests/diff.py", runner),
        ("grimble.toml", toml),
    ];
    for (rel, text) in files {
        let p = dir.path().join(rel);
        std::fs::create_dir_all(p.parent().expect("parent")).expect("mkdir");
        std::fs::write(p, text).expect("write");
    }
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).expect("walk");
    let model = ModelFiles::new()
        .with_component_reach(on)
        .with_file("model.grmb", model.as_bytes().to_vec());
    let b: Binding = grimble_bind::bind(&BindInput {
        root: dir.path(),
        entries: &walked.files,
        model: &model,
        modeled: &[],
        strict: false,
        rename_min_tokens: 12,
        ledger_dir: "tickets",
    });
    b.findings
        .iter()
        .filter(|f| f.rule == rule && f.message.contains(word))
        .map(|f| (f.reason.is_none(), f.message.clone()))
        .collect()
}

// frob:tests crates/grimble-bind/src/plan.rs::oracle_obs
#[test]
fn an_oracle_sharing_a_unit_with_what_it_compares_is_a_decided_error() {
    let h = findings((USES_COMMON, USES_COMMON, CALLS_BOTH), RUNNER, true);
    assert_eq!(h.len(), 1, "{h:?}");
    assert!(h[0].0, "decided, not Unresolved: {h:?}");
    assert!(
        h[0].1.contains("common.py::helper") && h[0].1.contains("both reach"),
        "{h:?}"
    );
}

// frob:tests crates/grimble-bind/src/plan.rs::oracle_obs
#[test]
fn a_shared_glob_exempts_the_common_helper() {
    let toml = format!("[evidence]\nshared = [\"common.py\"]\n\n{RUNNER}");
    assert!(findings((USES_COMMON, USES_COMMON, CALLS_BOTH), &toml, true).is_empty());
}

// frob:tests crates/grimble-bind/src/plan.rs::oracle_obs
#[test]
fn independent_implementations_are_clean() {
    assert!(findings((USES_COMMON, STANDS_ALONE, CALLS_BOTH), RUNNER, true).is_empty());
}

// frob:tests crates/grimble-bind/src/plan.rs::oracle_obs
#[test]
fn a_runner_that_never_calls_its_oracle_is_a_decided_error() {
    let h = findings((STANDS_ALONE, STANDS_ALONE, CALLS_ONE), RUNNER, true);
    assert_eq!(h.len(), 1, "{h:?}");
    assert!(
        h[0].0 && h[0].1.contains("does not reach its oracle"),
        "{h:?}"
    );
}

// frob:tests crates/grimble-bind/src/plan.rs::oracle_obs
#[test]
fn the_check_is_off_without_component_reach() {
    assert!(findings((USES_COMMON, USES_COMMON, CALLS_BOTH), RUNNER, false).is_empty());
}

// frob:tests crates/grimble-bind/src/plan.rs::fit_ob
#[test]
fn a_runner_comparing_a_unit_the_impl_does_not_bind_does_not_fit() {
    let toml = RUNNER.replace("subject.py::parse", "other.py::parse");
    let h = findings((STANDS_ALONE, STANDS_ALONE, CALLS_BOTH), &toml, true);
    assert_eq!(h.len(), 1, "one finding, not the reach check too: {h:?}");
    assert!(
        h[0].0 && h[0].1.contains("does not fit") && h[0].1.contains("other.py::parse"),
        "{h:?}"
    );
}

// frob:tests crates/grimble-bind/src/plan.rs::fit_ob
#[test]
fn compares_naming_the_bound_file_fits() {
    let toml = RUNNER.replace("subject.py::parse", "subject.py");
    let h = findings((STANDS_ALONE, STANDS_ALONE, CALLS_BOTH), &toml, true);
    assert!(h.iter().all(|f| !f.1.contains("does not fit")), "{h:?}");
}

/// A critical impl that cites a case runner and a plain unit test (two kinds when the runner is `differential`).
fn critical_model() -> String {
    MODEL.replace(
        "impl customer.lands for sc { handler \"subject.py::parse\"; verified_by \"cases/a\";",
        "impl customer.lands for sc { critical; handler \"subject.py::parse\"; verified_by \"cases/a\"; verified_by \"tests/test_w.py::test_run\";",
    )
}

/// The VMOD021 findings of the critical model.
fn kinds(repo: (&str, &str, &str), toml: &str, on: bool) -> Vec<(bool, String)> {
    rule_findings(repo, toml, on, (&critical_model(), "VMOD021", "impl"))
}

// frob:tests crates/grimble-bind/src/plan.rs::oracle_independent
#[test]
fn an_independent_oracle_fills_the_differential_slot() {
    let h = kinds((USES_COMMON, STANDS_ALONE, CALLS_BOTH), RUNNER, true);
    assert!(h.is_empty(), "test plus differential is two kinds: {h:?}");
}

// frob:tests crates/grimble-bind/src/plan.rs::oracle_independent
#[test]
fn a_failed_or_unchecked_oracle_is_only_a_test() {
    let shared = kinds((USES_COMMON, USES_COMMON, CALLS_BOTH), RUNNER, true);
    assert!(
        shared.len() == 1 && shared[0].0 && shared[0].1.contains("runner of 1 cases"),
        "{shared:?}"
    );
    assert!(shared[0].1.contains("(test, runner"), "{shared:?}");
    let off = kinds((USES_COMMON, STANDS_ALONE, CALLS_BOTH), RUNNER, false);
    assert_eq!(off.len(), 1, "the check is off, so one kind: {off:?}");
}
