//! The core-effects pack declares detector rows for C and C++, so no capability cell the libc
//! vocabulary can decide is unknown there.

// frob:ticket 01MAF117JHYC828NMK561294W2

use gob_ir::registry::{self, DetectorKind};
use gob_ir::Answer;

const DECIDED: &[&str] = &[
    "fs.read",
    "fs.write",
    "net.connect",
    "net.listen",
    "env.read",
    "process.spawn",
    "ffi",
];

// frob:tests crates/gob-ir/src/registry.rs::detectors
#[test]
fn every_decidable_atom_has_a_callee_detector_in_c_and_cpp() {
    for lang in ["c", "cpp"] {
        for atom in DECIDED {
            match registry::detectors(atom, lang) {
                Answer::Exact(k) => assert!(k.contains(&DetectorKind::Callee), "{atom} {lang}"),
                other => panic!("{atom} in {lang}: {other:?}"),
            }
        }
    }
}

// frob:tests crates/gob-ir/src/registry.rs::detectors
#[test]
fn code_eval_is_not_applicable_in_c_and_cpp() {
    for lang in ["c", "cpp"] {
        assert_eq!(registry::detectors("code.eval", lang), Answer::NotApplicable);
    }
}

// frob:tests crates/gob-ir/src/registry.rs::detectors
#[test]
fn an_atom_with_no_c_vocabulary_stays_unknown_and_other_languages_are_unchanged() {
    // `clock` has no libc rows: unknown is honest, not clean.
    assert_eq!(registry::detectors("clock", "c"), Answer::Unknown);
    assert_eq!(registry::detectors("clock", "cpp"), Answer::Unknown);
    // A language with no row is still unknown.
    assert_eq!(registry::detectors("fs.read", "cobol"), Answer::Unknown);
}
