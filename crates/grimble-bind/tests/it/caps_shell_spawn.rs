//! A spawned shell carries the effects of its script (ticket 01MA0EK11FB6BGD3T8Z0SZCGMZ): a
//! literal `bash -c` script's uses land on the spawn, and a script the analysis cannot read is a
//! loud `code.eval` (`unbounded-effect/arbitrary-execution`) or opaque-value finding naming why.

// frob:ticket 01MA0EK11FB6BGD3T8Z0SZCGMZ

use gob_rules::Severity;
use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

fn bind(src: &str, grants: &str) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("src")).unwrap();
    std::fs::create_dir_all(dir.path().join("design")).unwrap();
    std::fs::write(dir.path().join("src/a.sh"), src).unwrap();
    let model = format!(
        "grimble = \"2\";\nmodule m;\nnode a : trusted {{\n  owns \"src/**\";\n  may process.spawn because=\"x\";\n  {grants}\n}}\n"
    );
    std::fs::write(dir.path().join("design/model.grmb"), &model).unwrap();
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
    let mf = ModelFiles::new().with_file("design/model.grmb", model.into_bytes());
    grimble_bind::bind(&BindInput {
        root: dir.path(),
        entries: &walked.files,
        model: &mf,
        modeled: &[],
        strict: false,
        rename_min_tokens: 12,
        ledger_dir: "tickets",
    })
}

/// The CAP001 findings as (severity, message).
fn cap001(b: &Binding) -> Vec<(Severity, String)> {
    b.findings
        .iter()
        .filter(|f| f.rule == "CAP001")
        .map(|f| (f.severity, f.message.clone()))
        .collect()
}

/// Asserts one Error CAP001 on `code.eval` naming arbitrary execution and `why`.
fn assert_arbitrary(src: &str, why: &str) {
    let m = cap001(&bind(src, ""));
    assert!(
        m.iter().any(|(s, m)| *s == Severity::Error
            && m.contains("`code.eval`")
            && m.contains("unbounded-effect/arbitrary-execution")
            && m.contains(why)),
        "{src}: {m:?}"
    );
}

// frob:tests crates/grimble-bind/src/caps.rs::vocab_hits
#[test]
fn a_literal_script_carries_its_effects_onto_the_spawn() {
    let src = "bash -c 'curl http://x.example'\n";
    let m = cap001(&bind(src, ""));
    assert!(
        m.iter().any(|(s, m)| *s == Severity::Error
            && m.contains("`net.connect`")
            && m.contains("src/a.sh:1 sh.curl")),
        "{m:?}"
    );
    let granted = bind(src, "may net.connect because=\"x\";");
    assert!(cap001(&granted).is_empty(), "{:?}", granted.findings);
}

// frob:tests crates/grimble-bind/src/caps.rs::spawn_poison_atom
#[test]
fn a_dynamic_body_is_arbitrary_execution() {
    assert_arbitrary("bash -c \"$1\"\n", "a bash -c script built at run time");
}

// frob:tests crates/grimble-bind/src/caps.rs::spawn_poison_atom
#[test]
fn an_unparsable_or_too_deep_script_is_arbitrary_execution() {
    assert_arbitrary("bash -c 'if then'\n", "does not parse");
    let five = r#"bash -c 'sh -c "bash -c \"sh -c \\\"bash -c curl\\\"\""'"#;
    assert_arbitrary(five, "deeper than 4 layers");
}

// frob:tests crates/grimble-bind/src/caps.rs::spawn_poison_atom
#[test]
fn each_powershell_and_cmd_reason_is_arbitrary_execution() {
    for (src, why) in [
        ("pwsh -Command 'iex $s'\n", "Invoke-Expression"),
        ("powershell -EncodedCommand SQBFAFgA\n", "-EncodedCommand"),
        ("pwsh -Command \"$1\"\n", "built at run time"),
        ("pwsh -Command 'if ('\n", "does not parse"),
        // frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
        ("cmd /c \"$1\"\n", "a cmd /c script built at run time"),
        (
            "cmd /c 'if exist x'\n",
            "a cmd /c script that does not parse",
        ),
        ("fish -c 'ls'\n", "does not read"),
    ] {
        assert_arbitrary(src, why);
    }
}

// frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14
// frob:tests crates/grimble-bind/src/caps.rs::vocab_hits
#[test]
fn a_literal_powershell_script_carries_its_effects_onto_the_spawn() {
    let m = cap001(&bind("pwsh -Command 'Remove-Item x'\n", ""));
    assert!(
        m.iter().any(|(s, m)| *s == Severity::Error
            && m.contains("`fs.write`")
            && m.contains("ps.Remove-Item")),
        "{m:?}"
    );
    assert!(
        !m.iter().any(|(_, m)| m.contains("arbitrary-execution")),
        "{m:?}"
    );
}

// frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
// frob:tests crates/grimble-bind/src/caps.rs::spawned_script_languages
#[test]
fn a_literal_cmd_script_carries_its_effects_onto_the_spawn() {
    let m = cap001(&bind("cmd /c 'del x & curl http://x.example'\n", ""));
    for (atom, path) in [("`fs.write`", "bat.del"), ("`net.connect`", "bat.curl")] {
        assert!(
            m.iter()
                .any(|(s, m)| *s == Severity::Error && m.contains(atom) && m.contains(path)),
            "{atom}: {m:?}"
        );
    }
    assert!(
        !m.iter().any(|(_, m)| m.contains("arbitrary-execution")),
        "{m:?}"
    );
}

// frob:tests crates/grimble-bind/src/caps.rs::spawn_poison_atom
#[test]
fn an_option_built_at_run_time_is_opaque_value() {
    let m = cap001(&bind("sh $o -c 'ls'\n", ""));
    assert!(
        m.iter()
            .any(|(_, m)| m.contains("`unbounded-effect/opaque-value`")
                && m.contains("option built at run time")),
        "{m:?}"
    );
}

// frob:tests crates/grimble-bind/src/caps.rs::cap001
#[test]
fn a_poisoned_spawn_is_parked_by_no_accept_but_a_code_eval_grant_covers_it() {
    let src = "bash -c \"$1\"\n";
    let accepted = bind(
        src,
        "accept CAP001 atom=\"code.eval\" at=\"src/a.sh\" owner=lognd until=2999-01-01 because=\"x\";",
    );
    assert!(!cap001(&accepted).is_empty(), "{:?}", accepted.findings);
    let granted = bind(src, "may code.eval because=\"reviewed\";");
    assert!(cap001(&granted).is_empty(), "{:?}", granted.findings);
}
