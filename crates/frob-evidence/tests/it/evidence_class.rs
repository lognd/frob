//! The evidence class is a pure function of a record, and the reader accepts provider `commit`.

use frob_evidence::provider::{Capture, build_record};
use frob_evidence::record::{EvidenceClass, EvidenceRecord, Provider};
use frob_evidence::scrub::PathScrub;
use frob_evidence::{NonPassing, Workspace};

/// A passing record of `provider` over `tests`, in a fresh repository.
// frob:ticket 01MAMTBFS5A87D0J5YXF6ZD24X
fn record(provider: Provider, tests: &[&str]) -> EvidenceRecord {
    let dir = tempfile::tempdir().expect("tempdir");
    gob_git::Repo::init(dir.path()).expect("init");
    std::fs::write(
        dir.path().join("frob.toml"),
        "[tickets]\nref_mode = \"trunk\"\n",
    )
    .expect("frob.toml");
    let ws =
        Workspace::open(dir.path(), std::sync::Arc::new(gob_time::SystemClock)).expect("workspace");
    let cap = Capture {
        exit_code: Some(0),
        passed: true,
        measured: true,
        tests: tests.iter().map(|t| (*t).to_owned()).collect(),
        failed_tests: Vec::new(),
        non_passing: NonPassing::default(),
        transcript: "ok".to_owned(),
    };
    build_record(
        &ws.store,
        &PathScrub::new(&ws.root, &ws.root),
        provider,
        "x",
        &cap,
        &[1],
        ws.ledger.clock().now(),
    )
    .expect("record")
}

#[test]
fn a_runner_that_executed_tests_is_measured_and_one_that_ran_none_is_landed() {
    // frob:ticket 01MAMTBFS5A87D0J5YXF6ZD24X
    // frob:tests crates/frob-evidence/src/record.rs::class
    assert_eq!(
        record(Provider::Nextest, &["a::b"]).class(),
        EvidenceClass::Measured
    );
    assert_eq!(
        record(Provider::Command, &["a::b"]).class(),
        EvidenceClass::Measured
    );
    assert_eq!(
        record(Provider::Nextest, &[]).class(),
        EvidenceClass::Landed
    );
    assert_eq!(
        record(Provider::Command, &[]).class(),
        EvidenceClass::Landed
    );
}

#[test]
fn a_commit_or_file_record_is_landed_whatever_it_lists() {
    // frob:ticket 01MAMTBFS5A87D0J5YXF6ZD24X
    // frob:tests crates/frob-evidence/src/record.rs::class
    assert_eq!(
        record(Provider::Commit, &["a::b"]).class(),
        EvidenceClass::Landed
    );
    assert_eq!(
        record(Provider::File, &["a::b"]).class(),
        EvidenceClass::Landed
    );
}

#[test]
fn classes_rank_measured_over_attested_over_landed_over_waived() {
    // frob:ticket 01MAMTBFS5A87D0J5YXF6ZD24X
    // frob:tests crates/frob-evidence/src/record.rs::EvidenceClass
    assert!(EvidenceClass::Measured > EvidenceClass::Attested);
    assert!(EvidenceClass::Attested > EvidenceClass::Landed);
    assert!(EvidenceClass::Landed > EvidenceClass::Waived);
    assert_eq!(EvidenceClass::Attested.to_string(), "attested");
}

#[test]
fn the_reader_accepts_provider_commit_and_round_trips_it() {
    // frob:ticket 01MAMTBFS5A87D0J5YXF6ZD24X
    // frob:tests crates/frob-evidence/src/record.rs::Provider
    assert_eq!(
        "commit".parse::<Provider>().expect("parse"),
        Provider::Commit
    );
    assert!(
        Provider::NAMES.contains(&"commit"),
        "the writer is registered"
    );
    let rec = record(Provider::Commit, &[]);
    let text = toml::to_string(&rec).expect("serialise");
    assert!(text.contains("provider = \"commit\""), "{text}");
    let back: EvidenceRecord = toml::from_str(&text).expect("read back");
    assert_eq!(back.provider, Provider::Commit);
    assert_eq!(back.class(), EvidenceClass::Landed);
}
