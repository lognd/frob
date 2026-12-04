//! Corpus tests for the first NEAT rules: each bug fires, each fix is quiet.

// frob:ticket 01M3Z7151078ZAM6AM1GFWC6QP

use gob_languages::Language;
use grimble_lints::neat::{Options, Report, Rule, Verdict, scan};

fn run(src: &str) -> Report {
    scan(Language::Rust, src, &Options::default()).expect("corpus file parses")
}

fn rules(r: &Report) -> Vec<Rule> {
    r.findings.iter().map(|f| f.rule).collect()
}

// frob:tests crates/grimble-lints/src/neat/mod.rs::scan
#[test]
fn honest_unit_calling_the_clock_is_contradicted() {
    let bug = run(include_str!("../corpus/neat/honest_clock_bug.rs"));
    assert_eq!(rules(&bug), vec![Rule::EffectCeilingExceeded], "{bug:?}");
    assert_eq!(bug.claims[0].verdict, Verdict::Contradicted);
    assert!(bug.findings[0].message.contains("clock"));
    let fixed = run(include_str!("../corpus/neat/honest_clock_fixed.rs"));
    assert!(fixed.findings.is_empty(), "{fixed:?}");
}

// frob:tests crates/grimble-lints/src/neat/mod.rs::scan
#[test]
fn ruff_shape_dispatcher_fires_neat031_and_fix_is_clean() {
    let bug = run(include_str!("../corpus/neat/ruff_dispatcher_bug.rs"));
    assert_eq!(rules(&bug), vec![Rule::DispatchSiteOwnsLogic], "{bug:?}");
    let fixed = run(include_str!("../corpus/neat/ruff_dispatcher_fixed.rs"));
    assert!(fixed.findings.is_empty(), "{fixed:?}");
}

// frob:tests crates/grimble-lints/src/neat/mod.rs::scan
#[test]
fn unresolved_callee_leaves_the_claim_unverified() {
    let r = run("// frob:honest\nfn f(x: &T) -> u8 { x.mystery() }\n");
    assert!(r.findings.is_empty());
    assert_eq!(r.claims[0].verdict, Verdict::Unverified);
}

// frob:tests crates/grimble-lints/src/neat/mod.rs::scan
#[test]
fn a_local_callee_contributes_its_effects_transitively() {
    let r = run("// frob:pure\nfn f() { g() }\nfn g() { let _ = std::env::var(\"X\"); }\n");
    // g is unclaimed and calls the environment itself, so NEAT013 also reports it
    assert_eq!(
        rules(&r),
        vec![Rule::EffectCeilingExceeded, Rule::AmbientSourceCall],
        "{r:?}"
    );
}

// frob:tests crates/grimble-lints/src/neat/effects.rs::effects
#[test]
fn units_sharing_a_callee_each_get_its_effects_from_the_cache() {
    let r = run("// frob:pure
fn a() { c() }
// frob:pure
fn b() { c() }
// frob:pure
fn d() { e() }
fn c() { let _ = std::env::var(\"X\"); }
fn e() {}
");
    let verdicts: Vec<Verdict> = r.claims.iter().map(|c| c.verdict).collect();
    assert_eq!(
        verdicts,
        vec![
            Verdict::Contradicted,
            Verdict::Contradicted,
            Verdict::Verified
        ],
        "{r:?}"
    );
}

// frob:tests crates/grimble-lints/src/neat/mod.rs::scan
#[test]
fn shell_units_and_declared_atoms_are_not_flagged() {
    let r = run("// frob:effects clock\nfn f() { std::time::Instant::now(); }\n");
    assert!(r.findings.is_empty());
    assert_eq!(r.claims[0].verdict, Verdict::Verified);
}

/// `n` pure functions each calling the next; the last one reads the environment.
fn chain(n: usize) -> String {
    use std::fmt::Write as _;
    let mut src = String::new();
    for i in 0..n {
        let _ = write!(src, "// frob:pure\nfn f{i}() {{ f{}() }}\n", i + 1);
    }
    let _ = writeln!(src, "fn f{n}() {{ let _ = std::env::var(\"X\"); }}");
    src
}

// frob:tests crates/grimble-lints/src/neat/effects.rs::effects
#[test]
fn a_long_call_chain_gives_every_link_the_effects_at_its_end() {
    let r = run(&chain(1500));
    assert_eq!(r.claims.len(), 1500);
    assert!(
        r.claims.iter().all(|c| c.verdict == Verdict::Contradicted),
        "every link reaches the environment read"
    );
}

// frob:tests crates/grimble-lints/src/neat/effects.rs::effects
#[test]
fn mutually_recursive_callees_share_the_effects_of_their_cycle() {
    let r = run("// frob:pure
fn a() { b() }
fn b() { c(); a() }
fn c() { b(); let _ = std::env::var(\"X\"); }
// frob:pure
fn d() { d() }
");
    let verdicts: Vec<Verdict> = r.claims.iter().map(|c| c.verdict).collect();
    assert_eq!(
        verdicts,
        vec![Verdict::Contradicted, Verdict::Verified],
        "{r:?}"
    );
}
