//! Direct tests of `doctor::report` (frob:ticket 01M6H40PZZE3V5ZA9DD3T6JNG5).

// frob:tests crates/crunk/src/doctor.rs::report
#[allow(
    clippy::disallowed_methods,
    reason = "the payload root is compared as the text the doctor reports"
)]
#[test]
fn report_marks_a_repository_without_crunk_toml_absent() {
    let dir = tempfile::tempdir().expect("tempdir");
    let payload = crunk::doctor::report(dir.path());
    assert_eq!(payload.data.config.status, "absent");
    assert!(!payload.data.config.present);
    assert_eq!(payload.data.root, dir.path().display().to_string());
    assert_eq!(payload.data.version, env!("CARGO_PKG_VERSION"));
}

// frob:tests crates/crunk/src/doctor.rs::report
#[test]
fn report_prints_the_tailwind_presence_table() {
    let dir = tempfile::tempdir().expect("tempdir");
    let payload = crunk::doctor::report(dir.path());
    let items: Vec<&str> = payload
        .data
        .tailwind
        .rows
        .iter()
        .map(|r| r.item.as_str())
        .collect();
    assert_eq!(items, ["execution", "node", "tailwindcss", "helper"]);
}

// frob:ticket 01M9MHQ30JXC9NWETMHCC0RZMN
// frob:tests crates/crunk/src/doctor.rs::report
#[test]
fn report_gives_the_config_error_check_refuses_with() {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        dir.path().join("crunk.toml"),
        "[palette]\nink = \"#111111\"\n",
    )
    .expect("write spec");
    let refused = crunk_check::run(dir.path(), &crunk_check::CheckOptions::default())
        .err()
        .expect("check refuses the spec");
    let payload = crunk::doctor::report(dir.path());
    assert!(payload.data.config.present);
    assert_eq!(
        payload.data.config.status,
        refused.to_string(),
        "doctor and check read the same config error"
    );
}

// frob:ticket 01M9Q60VQFQEZP0SM24XSB73ZT
// frob:tests crates/crunk/src/doctor.rs::ConfigRow.is_problem
#[test]
fn a_config_is_a_problem_only_when_its_status_is_neither_ok_nor_absent() {
    let dir = tempfile::tempdir().expect("tempdir");
    let absent = crunk::doctor::report(dir.path());
    assert!(!absent.data.config.is_problem(), "absent is not a problem");
    std::fs::write(
        dir.path().join("crunk.toml"),
        "[palette]\nink = \"#111111\"\n",
    )
    .expect("write spec");
    let broken = crunk::doctor::report(dir.path());
    assert!(broken.data.config.is_problem(), "a refused spec is");
}
