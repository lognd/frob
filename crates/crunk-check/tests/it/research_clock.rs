//! UX009 and UX012 read today's date from the clock the run is given, never from the system.

// frob:ticket 01M912BCVEZBNHAVBT4J83C68P

use std::path::Path;
use std::sync::Arc;

use crunk_check::{CheckOptions, Crunk, run};
use gob_time::{FixedClock, Stamp};

/// 2026-06-01T00:00:00Z.
const JUNE_2026: i64 = 1_780_272_000;
/// 2026-07-15T00:00:00Z.
const JULY_2026: i64 = 1_784_073_600;
/// 2028-01-01T00:00:00Z.
const JAN_2028: i64 = 1_830_297_600;

fn write(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
    std::fs::write(path, text).expect("write");
}

/// A live project with the pack on, a research note from 2026-01-01 and an experiment started
/// 2026-05-20 that may run 30 days.
fn project() -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    let preset = crunk_spec::presets::preset("default").expect("default preset");
    write(
        dir.path(),
        "crunk.toml",
        &format!("phase = \"live\"\n{preset}\n[packs]\ndesign_cycle = true\n"),
    );
    write(
        dir.path(),
        "design/research/r1.md",
        "---\nid: r1\ndate: 2026-01-01\n---\nInterviews.",
    );
    write(
        dir.path(),
        "design/metrics/g.toml",
        "id = \"g\"\nheart = \"engagement\"\n",
    );
    write(
        dir.path(),
        "design/experiments/x.toml",
        "id = \"x\"\ncomponent = \"button\"\nvariants = [\"big\"]\nstarted = \"2026-05-20\"\nmax_age_days = 30\nguardrail = \"g\"\n",
    );
    dir
}

/// The ids of the UX009 and UX012 findings of a run whose clock reads unix second `at`.
fn dated_rules(dir: &Path, at: i64) -> Vec<String> {
    let opts = CheckOptions {
        clock: Some(Arc::new(FixedClock::new(Stamp::from_unix(at)))),
        ..CheckOptions::default()
    };
    run(dir, &opts)
        .expect("run")
        .report
        .findings
        .into_iter()
        .map(|f| f.rule.as_str().to_owned())
        .filter(|r| r == "UX009" || r == "UX012")
        .collect()
}

// frob:tests crates/crunk-check/src/research_pack.rs::Ux009
// frob:tests crates/crunk-check/src/research_pack.rs::Ux012
#[test]
fn a_young_note_and_experiment_are_clean() {
    let dir = project();
    assert!(dated_rules(dir.path(), JUNE_2026).is_empty());
}

// frob:tests crates/crunk-check/src/research_pack.rs::Ux012
#[test]
fn an_experiment_past_its_age_fires_when_the_clock_moves_on() {
    let dir = project();
    assert_eq!(dated_rules(dir.path(), JULY_2026), ["UX012"]);
}

// frob:tests crates/crunk-check/src/research_pack.rs::Ux009
#[test]
fn a_note_past_the_window_fires_when_the_clock_moves_on() {
    let dir = project();
    let found = dated_rules(dir.path(), JAN_2028);
    assert!(found.contains(&"UX009".to_owned()), "{found:?}");
}

// frob:tests crates/crunk-check/src/research_pack.rs::group
#[test]
fn a_run_with_no_clock_leaves_the_dated_rules_silent() {
    let dir = project();
    let report = gob_check::run(
        &Crunk::default(),
        dir.path(),
        &gob_check::RunOptions::default(),
    )
    .expect("run");
    let dated = report
        .findings
        .iter()
        .filter(|f| f.rule.as_str() == "UX009" || f.rule.as_str() == "UX012")
        .count();
    assert_eq!(dated, 0);
}
