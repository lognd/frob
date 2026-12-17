//! `vet --hook`: install-shaped command parsing and vetting.

use grimble_vet::{Advisory, Allowlist, Rule, Snapshot, parse_install, vet_command};

const ADVISORY: &str = r#"
[advisory]
id = "RUSTSEC-2099-0001"
package = "badcrate"
title = "memory corruption"
[versions]
patched = [">=1.2.3"]
"#;

const UNFIXED: &str = r#"
[advisory]
id = "RUSTSEC-2099-0002"
package = "deadcrate"
title = "unsound"
[versions]
patched = []
"#;

fn snapshot() -> Snapshot {
    Snapshot::new(vec![
        Advisory::parse("t", ADVISORY).expect("advisory"),
        Advisory::parse("t", UNFIXED).expect("advisory"),
    ])
}

// frob:ticket 01MA2BYCK3VSK9WM3CQ223JRPM
fn allowing(entries: &[&str]) -> Allowlist {
    Allowlist {
        allow: entries.iter().map(|s| (*s).to_owned()).collect(),
    }
}

#[test]
fn parses_cargo_add_with_flags_and_pins() {
    let r = parse_install("cargo add serde@1.0.0 tokio --features full -F rt");
    let got: Vec<_> = r
        .iter()
        .map(|i| (i.name.as_str(), i.version.as_deref()))
        .collect();
    assert_eq!(got, [("serde", Some("1.0.0")), ("tokio", None)]);
}

#[test]
fn parses_install_after_a_chain() {
    let r =
        parse_install("cd x && cargo +nightly install --locked ripgrep --version 14.0.0 | tee log");
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].name, "ripgrep");
    assert_eq!(r[0].version.as_deref(), Some("14.0.0"));
}

#[test]
fn ignores_other_commands() {
    assert!(parse_install("cargo build --release && ls").is_empty());
}

#[test]
fn skips_git_installs() {
    assert!(parse_install("cargo install --git https://example.com/x").is_empty());
}

#[test]
fn skips_path_installs() {
    assert!(parse_install("cargo add foo --path ../foo").is_empty());
}

#[test]
fn blocks_an_unvetted_crate() {
    let rep = vet_command("cargo add evil", &allowing(&["serde"]), &snapshot());
    assert_eq!(rep.errors(), 1);
    assert_eq!(rep.findings[0].rule, Rule::UnvettedDirect);
}

#[test]
fn allows_a_vetted_crate() {
    let rep = vet_command("cargo add serde", &allowing(&["serde"]), &snapshot());
    assert_eq!(rep.errors(), 0);
    assert_eq!(rep.examined, 1);
}

#[test]
fn blocks_a_pinned_advisory_version() {
    let rep = vet_command(
        "cargo add badcrate@1.0.0",
        &allowing(&["badcrate"]),
        &snapshot(),
    );
    assert_eq!(rep.findings.len(), 1);
    assert_eq!(rep.findings[0].rule, Rule::Advisory);
}

#[test]
fn allows_a_pinned_patched_version() {
    let rep = vet_command(
        "cargo add badcrate@1.2.3",
        &allowing(&["badcrate"]),
        &snapshot(),
    );
    assert_eq!(rep.errors(), 0);
}

#[test]
fn unpinned_allows_a_fixed_advisory() {
    let ok = vet_command("cargo add badcrate", &allowing(&["badcrate"]), &snapshot());
    assert_eq!(ok.errors(), 0);
}

#[test]
fn unpinned_blocks_an_unfixed_advisory() {
    let bad = vet_command(
        "cargo add deadcrate",
        &allowing(&["deadcrate"]),
        &snapshot(),
    );
    assert_eq!(bad.errors(), 1);
}

#[test]
fn reads_an_install_behind_env_assignments_and_wrappers() {
    // frob:tests crates/grimble-vet/src/hook.rs::parse_install
    for line in [
        "RUSTFLAGS=-Cdebuginfo=0 cargo add evil",
        "env FOO=1 cargo add evil",
        "sudo -E cargo add evil",
        "time cargo add evil",
    ] {
        let names: Vec<_> = parse_install(line).into_iter().map(|i| i.name).collect();
        assert_eq!(names, ["evil"], "{line}");
    }
}

#[test]
fn reads_an_install_inside_a_subshell_or_a_shell_script() {
    // frob:tests crates/grimble-vet/src/hook.rs::parse_install
    for line in [
        "(cargo add evil)",
        "echo $(cargo add evil)",
        "bash -c 'cargo add evil'",
        "sh -lc \"cargo add evil\"",
    ] {
        let names: Vec<_> = parse_install(line).into_iter().map(|i| i.name).collect();
        assert_eq!(names, ["evil"], "{line}");
    }
}

#[test]
fn a_shell_script_nested_past_the_limit_is_not_read_further() {
    // frob:tests crates/grimble-vet/src/hook.rs::parse_install
    let deep = format!("{}cargo add evil", "bash -c ".repeat(9));
    assert!(parse_install(&deep).is_empty());
}

#[test]
fn an_exact_version_with_an_equals_sign_still_meets_its_advisory() {
    // frob:tests crates/grimble-vet/src/hook.rs::vet_command
    let rep = vet_command(
        "cargo add badcrate@=1.0.0",
        &allowing(&["badcrate"]),
        &snapshot(),
    );
    assert_eq!(rep.findings.len(), 1);
    assert_eq!(rep.findings[0].rule, Rule::Advisory);
}

// frob:ticket 01M93J785JVMG4DS3TETK77V27
// frob:tests crates/grimble-vet/src/hook.rs::cargo_subcommand
#[test]
fn reads_an_install_behind_cargo_global_flags() {
    for line in [
        "cargo --locked add evil",
        "cargo -q install evil",
        "cargo +nightly --config net.offline=true add evil",
        "cargo -Z unstable-options add evil",
    ] {
        let names: Vec<_> = parse_install(line).into_iter().map(|i| i.name).collect();
        assert_eq!(names, ["evil"], "{line}");
    }
}

// frob:ticket 01M93J785JVMG4DS3TETK77V27
// frob:tests crates/grimble-vet/src/hook.rs::cargo_subcommand
#[test]
fn cargo_global_flags_alone_install_nothing() {
    assert!(parse_install("cargo --locked build").is_empty());
    assert!(parse_install("cargo --config").is_empty());
}

// frob:ticket 01M93J78JF41D46624QFMR3G8E
// frob:tests crates/grimble-vet/src/hook.rs::wrapper_flag_takes_value
#[test]
fn reads_an_install_behind_a_wrapper_flag_with_a_value() {
    for line in [
        "sudo -u root cargo add evil",
        "sudo --user root -E cargo add evil",
        "nice -n 5 cargo add evil",
        "env -u HOME cargo add evil",
    ] {
        let names: Vec<_> = parse_install(line).into_iter().map(|i| i.name).collect();
        assert_eq!(names, ["evil"], "{line}");
    }
}

// frob:ticket 01M93J78JF41D46624QFMR3G8E
// frob:tests crates/grimble-vet/src/hook.rs::command_tokens
#[test]
fn a_wrapper_flag_with_no_value_left_reads_nothing_and_does_not_panic() {
    assert!(parse_install("sudo -u").is_empty());
    assert!(parse_install("time -p cargo build").is_empty());
}

// frob:ticket 01M9R5G30KN973CGFQ0YDS7365
// frob:tests crates/grimble-vet/src/hook.rs::parse_depth
#[test]
fn an_install_behind_xargs_eval_or_expansion_is_not_read_as_clean() {
    for line in [
        "xargs cargo add evil",
        "eval \"cargo add evil\"",
        "cargo $(echo add) evil",
        "c=cargo; $c add evil",
        "env -S \"cargo add evil\"",
        "echo evil | xargs -n1 cargo add",
    ] {
        assert!(!parse_install(line).is_empty(), "{line}");
    }
    assert!(parse_install("echo hi | xargs -n1 echo").is_empty());
}

// frob:ticket 01M9R5G30KN973CGFQ0YDS7365
// frob:tests crates/grimble-vet/src/hook.rs::shell_c_flag
#[test]
fn a_shell_flag_that_is_not_dash_c_does_not_start_a_script() {
    assert!(parse_install("sh -x cargo add evil").is_empty());
    assert_eq!(parse_install("sh -lc 'cargo add evil'").len(), 1);
}
