//! `frob rule fix ID FILE` end to end: machine fixes rewrite the file, `--dry-run` does not.

// frob:ticket 01MADYTJKVFXH33RCN8T2D1028

use gob_cli::run_for_test;

const RULE: &str = "rule NOPE001 \"unwrap\" {\n  lang rust\n  find c: `$X.unwrap()`\n  report c \"no unwrap\"\n  fix c -> `$X.expect(\"msg\")` [machine]\n  explain \"\"\"\n    Unwrap panics.\n\n    ## Remedy\n    Use expect.\n  \"\"\"\n}\n";

fn repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let init = std::process::Command::new("git")
        .args(["init", "-q"])
        .current_dir(dir.path())
        .status()
        .unwrap();
    assert!(init.success());
    crate::common::seed_trunk(dir.path());
    let (code, out, err) = run_for_test(&frob_cli::cli(), &["init"], dir.path());
    assert_eq!(code, 0, "{out}{err}");
    std::fs::create_dir_all(dir.path().join("rules")).unwrap();
    std::fs::write(dir.path().join("rules/NOPE001.grl"), RULE).unwrap();
    std::fs::write(
        dir.path().join("a.rs"),
        "fn b() {\n    let a = x.unwrap();\n}\n",
    )
    .unwrap();
    dir
}

// frob:tests crates/gob-product/src/rule_cmd.rs::rule_verbs
#[test]
fn rule_fix_dry_run_leaves_the_file_and_the_real_run_rewrites_it() {
    let dir = repo();
    let cli = frob_cli::cli();
    let (code, out, err) = run_for_test(
        &cli,
        &["rule", "fix", "NOPE001", "a.rs", "--dry-run", "--text"],
        dir.path(),
    );
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("would apply"), "{out}");
    assert!(
        std::fs::read_to_string(dir.path().join("a.rs"))
            .unwrap()
            .contains("unwrap")
    );
    let (code, out, err) = run_for_test(
        &cli,
        &["rule", "fix", "NOPE001", "a.rs", "--text"],
        dir.path(),
    );
    assert_eq!(code, 0, "{out}{err}");
    let after = std::fs::read_to_string(dir.path().join("a.rs")).unwrap();
    assert!(after.contains("x.expect(\"msg\")"), "{after}");
}

// frob:tests crates/gob-product/src/rule_cmd.rs::rule_verbs
#[test]
fn rule_fix_with_an_unknown_rule_names_the_next_command() {
    let dir = repo();
    let (code, out, err) = run_for_test(
        &frob_cli::cli(),
        &["rule", "fix", "ZZZ999", "a.rs"],
        dir.path(),
    );
    assert_eq!(code, 2, "{out}{err}");
    assert!(format!("{out}{err}").contains("rule check"), "{out}{err}");
}
