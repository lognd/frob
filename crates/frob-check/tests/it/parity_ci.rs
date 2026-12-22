//! Parity of the native `CI001` and `CI003` (`grimble-ci`) with their GRL forms under `packs/std/ported`
//! over the same workflow fixtures, through `frob_check::parity` (GRL v2 slice S11, YAML-key family).

// frob:ticket 01MADZH3TCG0QAF5F5XWQ19VRM

use frob_check::parity::{Observed, diff, grl_observed, observe_lines};
use grimble_ci::{CiConfig, CiInput, analyze};

use super::parity::ledger_for;

const GRL_CI001: &str = include_str!("../../../../packs/std/ported/CI001.grl");
const GRL_CI003: &str = include_str!("../../../../packs/std/ported/CI003.grl");

/// The 1-based line holding byte offset `at` of `text`.
// frob:ticket 01MADZH3TCG0QAF5F5XWQ19VRM
fn line_at(text: &str, at: usize) -> u32 {
    let head = &text.as_bytes()[..at.min(text.len())];
    let breaks = head.split(|b| *b == b'\n').count();
    u32::try_from(breaks).expect("line fits")
}

/// The native `rule` findings of `grimble-ci` over `files`, as observations.
// frob:ticket 01MADZH3TCG0QAF5F5XWQ19VRM
fn native(rule: &str, files: &[(&str, &str)]) -> Vec<Observed> {
    let paths: Vec<String> = files.iter().map(|(p, _)| (*p).to_owned()).collect();
    let read = |p: &str| {
        files
            .iter()
            .find(|(f, _)| *f == p)
            .map(|(_, t)| (*t).to_owned())
    };
    let config = CiConfig::default();
    let report = analyze(&CiInput {
        files: &paths,
        read: &read,
        config: &config,
    });
    let found: Vec<(&str, u32)> = report
        .findings
        .iter()
        .filter(|v| v.rule == rule)
        .map(|v| {
            let text = files.iter().find(|(f, _)| *f == v.file).expect("file").1;
            (
                files.iter().find(|(f, _)| *f == v.file).expect("file").0,
                line_at(text, v.range.0),
            )
        })
        .collect();
    observe_lines(rule, &found)
}

/// Assert native and GRL agree on `rule` over `files`, and that the fixture makes it fire when `fires`.
// frob:ticket 01MADZH3TCG0QAF5F5XWQ19VRM
fn agree(rule: &str, grl: &str, fixtures: &[(&str, &str)], fires: bool) {
    let n = native(rule, fixtures);
    let g = grl_observed(rule, &format!("{rule}.grl"), grl, fixtures).expect("GRL runs");
    assert_eq!(!n.is_empty(), fires, "native {rule} fires: {n:?}");
    diff(&n, &g).assert_agrees(&ledger_for(rule, fixtures));
}

const WF: &str = ".github/workflows/ci.yml";

// frob:tests crates/frob-check/src/parity.rs::grl_observed
#[test]
fn ci001_agrees_on_pinned_unpinned_local_and_docker_uses() {
    let text = "name: ci\non: push\njobs:\n  build:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v4\n      - uses: actions/cache@0123456789abcdef0123456789abcdef01234567\n      - uses: ./local\n      - uses: docker://alpine:3\n      - uses: docker://alpine@sha256:abc\n      - uses: owner/act\n  call:\n    uses: org/repo/.github/workflows/x.yml@main\n";
    agree("CI001", GRL_CI001, &[(WF, text)], true);
}

// frob:tests crates/frob-check/src/parity.rs::grl_observed
#[test]
fn ci001_agrees_on_a_fully_pinned_workflow() {
    let text = "on: push\njobs:\n  b:\n    steps:\n      - uses: a/b@0123456789abcdef0123456789abcdef01234567\n";
    agree("CI001", GRL_CI001, &[(WF, text)], false);
}

// frob:tests crates/frob-check/src/parity.rs::grl_observed
#[test]
fn ci003_agrees_on_write_all() {
    let text = "permissions: write-all\njobs:\n  b:\n    runs-on: x\n";
    agree("CI003", GRL_CI003, &[(WF, text)], true);
}

// frob:tests crates/frob-check/src/parity.rs::grl_observed
#[test]
fn ci003_agrees_on_a_write_scope() {
    let text =
        "name: x\npermissions:\n  contents: read\n  packages: write\njobs:\n  b:\n    runs-on: x\n";
    agree("CI003", GRL_CI003, &[(WF, text)], true);
}

// frob:tests crates/frob-check/src/parity.rs::grl_observed
#[test]
fn ci003_agrees_on_read_only() {
    let text = "permissions:\n  contents: read\njobs:\n  b:\n    runs-on: x\n";
    agree("CI003", GRL_CI003, &[(WF, text)], false);
}

// frob:tests crates/frob-check/src/parity.rs::grl_observed
#[test]
fn ci003_agrees_on_a_job_level_write_all() {
    let text = "jobs:\n  b:\n    permissions: write-all\n    runs-on: x\n";
    agree("CI003", GRL_CI003, &[(WF, text)], false);
}

// frob:tests crates/gob-plan/src/examples/runner.rs::run_example
#[test]
fn ported_forms_pass_their_own_examples() {
    for (name, src) in [("CI001.grl", GRL_CI001), ("CI003.grl", GRL_CI003)] {
        let parsed = gob_plan::grl::parse(gob_text::FileInterner::new().intern(name), src);
        assert!(parsed.is_ok(), "{name}: {:?}", parsed.errors);
        let rule = &parsed.file.rules[0];
        assert!(
            rule.examples.len() >= 2,
            "{name} needs fire and clean examples"
        );
        for (i, e) in rule.examples.iter().enumerate() {
            let r = gob_plan::examples::run_example(rule, e)
                .unwrap_or_else(|err| panic!("{name} example {i}: {err}"));
            assert!(r.passed, "{name} example {i}: {}", r.diff);
        }
    }
}
