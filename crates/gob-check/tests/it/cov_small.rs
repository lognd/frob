//! The adoption-skip line, the level-lowering fingerprint and the unapproved level waiver.

use std::collections::BTreeSet;

use gob_check::adoption_state::{Judge, Skip, level_fingerprint, level_waived, skips_in};
use gob_lock::Policy;

fn skip() -> Skip {
    Skip {
        capability: "level".to_owned(),
        reason: "migrating".to_owned(),
        ticket: "01MB6JWQ8VYGH9D5TRV7PAX27Q".to_owned(),
    }
}

// frob:ticket 01MB6JWQ8VYGH9D5TRV7PAX27Q
// frob:tests crates/gob-check/src/adoption_state.rs::Skip.toml_line
#[test]
fn a_skip_line_reads_back_as_the_same_skip() {
    let line = skip().toml_line();
    assert!(line.contains("capability = \"level\""), "{line}");
    let text = format!("[adoption]\nskip = [{line}]\n");
    assert_eq!(skips_in(&text), vec![skip()]);
}

// frob:ticket 01MB6JWQ8VYGH9D5TRV7PAX27Q
// frob:tests crates/gob-check/src/adoption_state.rs::level_fingerprint
#[test]
fn the_level_fingerprint_pins_the_exact_change() {
    let base = level_fingerprint("why", "T1", 3, Some(2));
    assert_eq!(base, level_fingerprint("why", "T1", 3, Some(2)));
    assert_ne!(base, level_fingerprint("why", "T1", 3, Some(0)));
    assert_ne!(base, level_fingerprint("why", "T1", 3, None));
    assert_ne!(base, level_fingerprint("other", "T1", 3, Some(2)));
    assert_ne!(base, level_fingerprint("why", "T2", 3, Some(2)));
}

// frob:ticket 01MB6JWQ8VYGH9D5TRV7PAX27Q
// frob:tests crates/gob-check/src/adoption_state.rs::level_waived
// frob:tests crates/gob-check/src/adoption_state.rs::Judge.level_waived
#[test]
fn a_level_skip_without_an_independent_approval_waives_nothing() {
    let text = format!("[adoption]\nskip = [{}]\n", skip().toml_line());
    let authors = BTreeSet::new();
    assert!(!level_waived(
        &text,
        &[],
        &Policy::default(),
        &authors,
        3,
        Some(2)
    ));
    assert!(!level_waived(
        "",
        &[],
        &Policy::default(),
        &authors,
        3,
        Some(2)
    ));
    let judge = Judge {
        toml: text,
        ..Judge::default()
    };
    assert!(!judge.level_waived(3, Some(2)));
    assert!(!Judge::default().level_waived(3, None));
}
