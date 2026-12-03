//! `Plan::apply` writes only files inside the root, atomically, and never through a link.

// frob:ticket 01M5A7E4S1CQJ834X4409EPWW0

use grimble_bind::shrink::Plan;

fn plan_of(file: &str, text: &str) -> Plan {
    let mut plan = Plan::default();
    plan.edited.insert(file.to_owned(), text.to_owned());
    plan
}

// frob:tests crates/grimble-bind/src/shrink.rs::Plan.apply
#[test]
fn an_edited_file_is_written_whole_under_the_root() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("design")).unwrap();
    plan_of(
        "design/m.grmb",
        "module m;
",
    )
    .apply(dir.path())
    .unwrap();
    let written = std::fs::read_to_string(dir.path().join("design/m.grmb")).unwrap();
    assert_eq!(
        written,
        "module m;
"
    );
}

// frob:tests crates/grimble-bind/src/shrink.rs::Plan.apply
#[test]
fn a_path_that_leaves_the_root_is_refused_and_nothing_is_written() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("repo");
    std::fs::create_dir_all(&root).unwrap();
    let err = plan_of(
        "../outside.grmb",
        "x
",
    )
    .apply(&root)
    .unwrap_err();
    assert!(err.to_string().contains("outside.grmb"), "{err}");
    assert!(!dir.path().join("outside.grmb").exists());
}

// frob:tests crates/grimble-bind/src/shrink.rs::Plan.apply
#[cfg(unix)]
#[test]
fn a_symlinked_model_file_is_refused_and_its_target_is_left_alone() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("secret.txt");
    // frob:accept LOG001 because="test fixture writes a temp file, not log output"
    std::fs::write(
        &target, "keep
",
    )
    .unwrap();
    std::os::unix::fs::symlink(&target, dir.path().join("m.grmb")).unwrap();
    assert!(
        plan_of(
            "m.grmb", "x
"
        )
        .apply(dir.path())
        .is_err()
    );
    assert_eq!(
        std::fs::read_to_string(&target).unwrap(),
        "keep
"
    );
}
