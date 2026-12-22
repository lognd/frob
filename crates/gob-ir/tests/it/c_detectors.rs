//! The core-effects pack declares detector rows for C and C++, so no capability cell the libc
//! vocabulary can decide is unknown there.

// frob:ticket 01MAF117JHYC828NMK561294W2
// frob:ticket 01MAF11KE2J4J001N2C9YDPNGP

use gob_ir::Answer;
use gob_ir::registry::{self, DetectorKind};

const DECIDED: &[&str] = &[
    "fs.read",
    "fs.write",
    "net.connect",
    "net.listen",
    "env.read",
    "process.spawn",
    "ffi",
    "clock",
    "rng",
    "exit",
    "stdio.read",
    "stdio.write",
    "env.write",
    "thread",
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
        assert_eq!(
            registry::detectors("code.eval", lang),
            Answer::NotApplicable
        );
    }
}

// frob:tests crates/gob-ir/src/registry.rs::detectors
#[test]
fn an_atom_with_no_c_vocabulary_stays_unknown_and_other_languages_are_unchanged() {
    // `unsafe` and the database atoms have no libc rows: unknown is honest, not clean.
    for atom in ["unsafe", "db.query", "db.exec", "db.ddl", "db.admin"] {
        assert_eq!(registry::detectors(atom, "c"), Answer::Unknown, "{atom}");
        assert_eq!(registry::detectors(atom, "cpp"), Answer::Unknown, "{atom}");
    }
    // A language with no row is still unknown.
    assert_eq!(registry::detectors("fs.read", "cobol"), Answer::Unknown);
}
