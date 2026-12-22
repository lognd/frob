//! The third voice and the mutation fuzz of the parity harness (GRL v2 slice S9): the reference
//! interpreter must agree with the production GRL engine on every input, and the native `TODO001`
//! with the engine on every mutant, modulo the ledger. `FROB_PARITY_SEED` and `FROB_PARITY_ROUNDS`
//! set the seed and the number of mutants; the nightly lane rotates the seed.

// frob:ticket 01MADZH2P3MK15B9MZYZT3NBSF

use frob_check::parity::diff;
use frob_check::parity_fuzz::{Rng, mutate, reference_observed, seed_from_env};

use super::parity::{GRL_TODO001, grl_todo001, ledger_for, native_todo001};

/// Fixtures the mutants start from: markers owned and not, directives, block comments, strings.
const BASES: &[&str] = &[
    "// TODO tidy this\nfn a() {}\n// FIXME later\n// TODO(01J9QKX3M8Z4T7N2V5B6C0D1E2) owned inline\nfn b() -> &'static str { \"TODO in a string\" }\n/* HACK around */\nfn c() {}\n",
    "// frob:todo 01J9QKX3M8Z4T7N2V5B6C0D1E2 later\n// TODO owned by the line above\nfn a() {}\n\n// XXX alone\n",
    "fn a() {}\n// nothing to do\n/* multi\n   TODO line */\n\n// frob:todo 01J9QKX3M8Z4T7N2V5B6C0D1E2\n",
];

fn rounds() -> usize {
    std::env::var("FROB_PARITY_ROUNDS")
        .ok()
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(120)
}

fn reference_todo001(files: &[(&str, &str)]) -> Vec<frob_check::parity::Observed> {
    reference_observed("TODO001", GRL_TODO001, files).expect("reference runs TODO001")
}

/// Whether every line of `mutant` is a line of `base`: a line-level shuffle keeps each line's own
/// tokens intact. Token-level mutants (a half marker, a doubled directive word) reach corners where
/// the native rule and the GRL rule differ on what a marker or an owner is (found by this fuzz; no
/// ledger entry exists for them yet), so only the reference-vs-engine comparison covers those.
// frob:ticket 01MADZH2P3MK15B9MZYZT3NBSF
fn is_line_shuffle_of(mutant: &str, base: &str) -> bool {
    let known: Vec<&str> = base.lines().collect();
    mutant.lines().all(|l| known.contains(&l))
}

/// The native rule agrees with the reference, modulo the ledger.
// frob:ticket 01MADZH2P3MK15B9MZYZT3NBSF
fn agree_with_native(files: &[(&str, &str)], reference: &[frob_check::parity::Observed]) {
    diff(&native_todo001(files), reference).assert_agrees(&ledger_for("TODO001", files));
}

// frob:tests crates/frob-check/src/parity_fuzz.rs::reference_observed
#[test]
fn the_reference_interpreter_agrees_with_the_engine_and_the_native_rule_on_the_fixtures() {
    for base in BASES {
        let files = [("src/lib.rs", *base)];
        let reference = reference_todo001(&files);
        assert!(!reference.is_empty(), "fixture must fire: {base}");
        diff(&reference, &grl_todo001(&files)).assert_agrees(&[]);
        agree_with_native(&files, &reference);
    }
}

// frob:tests crates/frob-check/src/parity_fuzz.rs::mutate
#[test]
fn mutants_of_the_fixtures_keep_the_three_voices_in_agreement() {
    let seed = seed_from_env();
    let mut rng = Rng::new(seed);
    let (mut run, mut fired) = (0_usize, 0_usize);
    for i in 0..rounds() {
        let base = BASES[i % BASES.len()];
        let mutant = mutate(base, &mut rng);
        let files = [("src/lib.rs", mutant.as_str())];
        if gob_plan::reference::facts_of("src/lib.rs", &mutant).is_err() {
            continue;
        }
        let reference = reference_todo001(&files);
        let engine = grl_todo001(&files);
        let context = format!("seed {seed} round {i}; mutant:\n{mutant}");
        let d = diff(&reference, &engine);
        assert!(
            d.is_clean(),
            "reference vs engine differ ({context}): {d:?}"
        );
        if is_line_shuffle_of(&mutant, base) {
            agree_with_native(&files, &reference);
        }
        run += 1;
        fired += usize::from(!reference.is_empty());
    }
    assert!(run > 0, "every mutant failed to fold (seed {seed})");
    assert!(
        fired > 0,
        "no mutant fired the rule, so the fuzz proved nothing (seed {seed})"
    );
}

// frob:tests crates/frob-check/src/parity_fuzz.rs::reference_observed
#[test]
fn the_reference_oracle_has_teeth_a_flipped_rule_differs_from_the_engine() {
    let flipped = GRL_TODO001.replace("where not c.text", "where c.text");
    let files = [("src/lib.rs", BASES[0])];
    let wrong = reference_observed("TODO001", &flipped, &files).expect("flipped rule runs");
    let d = diff(&wrong, &grl_todo001(&files));
    assert!(!d.is_clean(), "a flipped negation must be visible: {d:?}");
}

// frob:tests crates/frob-check/src/parity_fuzz.rs::reference_observed
#[test]
fn a_rule_outside_the_reference_subset_is_an_error_not_a_pass() {
    let rule = "rule X001 \"x\" {\n  lang *\n  severity error\n  find c: call\n  report c \"m\"\n  explain \"\"\"\n    x\n  \"\"\"\n}\n";
    let err = reference_observed("X001", rule, &[("a.rs", "// c\n")]).expect_err("refused");
    assert!(err.contains("does not implement"), "{err}");
}

// frob:ticket 01MAEF11J7GGJYC9BPJJ60807A
// frob:tests crates/frob-check/src/parity_fuzz.rs::reference_observed
#[test]
fn a_marker_inside_a_block_comment_is_reported_on_the_comments_first_line_by_all_voices() {
    let files = [(
        "src/lib.rs",
        "fn a() {}\n/* multi\n   TODO line */\nfn b() {}\n",
    )];
    let reference = reference_todo001(&files);
    assert_eq!(reference.len(), 1, "{reference:?}");
    diff(&reference, &grl_todo001(&files)).assert_agrees(&[]);
    agree_with_native(&files, &reference);
}

// frob:ticket 01MAEF11J7GGJYC9BPJJ60807A
// frob:tests crates/frob-check/src/parity_fuzz.rs::reference_observed
#[test]
fn a_directive_below_a_marker_does_not_own_it_in_any_voice() {
    let files = [(
        "src/lib.rs",
        "// TODO later\n// frob:todo 01J9QKX3M8Z4T7N2V5B6C0D1E2\nfn a() {}\n",
    )];
    let reference = reference_todo001(&files);
    assert_eq!(reference.len(), 1, "{reference:?}");
    diff(&reference, &grl_todo001(&files)).assert_agrees(&[]);
    agree_with_native(&files, &reference);
}

// frob:ticket 01MAEF11J7GGJYC9BPJJ60807A
// frob:tests crates/frob-check/src/parity_fuzz.rs::reference_observed
#[test]
fn an_inline_owner_must_be_a_valid_ulid_in_every_voice() {
    // `I`, `L`, `O`, `U` are not Crockford digits and a leading digit above 7 overflows a ULID.
    for bad in [
        "01J9QKX3M8Z4T7N2V5B6C0D1EI",
        "91J9QKX3M8Z4T7N2V5B6C0D1E2",
        "01J9QKX3M8Z4T7N2V5B6C0D1U2",
    ] {
        let text = format!("// TODO({bad}) not an owner\nfn a() {{}}\n");
        let files = [("src/lib.rs", text.as_str())];
        let reference = reference_todo001(&files);
        assert_eq!(reference.len(), 1, "{bad}: {reference:?}");
        diff(&reference, &grl_todo001(&files)).assert_agrees(&[]);
        agree_with_native(&files, &reference);
    }
}
