//! `frob check` reports line and column of the text its offsets were computed on, whatever the checkout's line endings.

use crate::common;

use std::path::Path;

use serde_json::Value;

const BOM: &str = "\u{feff}";

fn git(root: &Path, args: &[&str]) {
    let out = std::process::Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .expect("run git");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// A committed repository whose worktree file `name` holds `lines` joined by `eol` under `core.autocrlf=true`.
fn repo(name: &str, lines: &[String], eol: &str, bom: bool) -> tempfile::TempDir {
    let dir = common::git_repo();
    let root = dir.path();
    git(root, &["config", "core.autocrlf", "true"]);
    std::fs::write(root.join("frob.toml"), "").expect("frob.toml");
    std::fs::write(root.join(".gitignore"), ".frob/\n").expect("gitignore");
    let prefix = if bom { BOM } else { "" };
    let body = format!("{prefix}{}{eol}", lines.join(eol));
    std::fs::write(root.join(name), body).expect("write");
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "init"]);
    dir
}

/// `(line, column)` of every finding of `rule`, as `frob check --json` reports them.
fn positions(root: &Path, rule: &str, text: bool) -> Vec<(u64, u64)> {
    let out = common::frob_command()
        .current_dir(root)
        .args(["check", "--skip-tools", "--only", rule, "--json"])
        .output()
        .expect("run frob");
    let v: Value = serde_json::from_slice(&out.stdout).expect("json");
    let at = |f: &Value| {
        (
            f["line"].as_u64().expect("line"),
            f["column"].as_u64().expect("col"),
        )
    };
    let found: Vec<(u64, u64)> = v["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .filter(|f| f["rule"] == rule)
        .map(at)
        .collect();
    if text {
        let rendered = v["data"]["lines"].as_array().expect("lines");
        for ((line, col), l) in found.iter().zip(rendered) {
            let l = l.as_str().expect("line text");
            assert!(l.contains(&format!(":{line}:{col}:")), "{l}");
        }
    }
    found
}

fn marker() -> String {
    ["TO", "DO"].concat()
}

fn padded(tail: &str) -> Vec<String> {
    let mut lines = vec!["x=1".to_owned(); 50];
    lines.push(tail.to_owned());
    lines
}

// frob:ticket 01M8M8PKGCGP6TVWC4FXXEMXWE
// frob:tests crates/frob-check/src/verb.rs::sources_of
#[test]
fn a_crlf_checkout_under_autocrlf_reports_the_line_of_the_lf_checkout() {
    let tail = format!("# {} late", marker());
    let lf = repo("big.py", &padded(&tail), "\n", false);
    let crlf = repo("big.py", &padded(&tail), "\r\n", false);
    assert_eq!(positions(lf.path(), "TODO001", true), vec![(51, 3)]);
    assert_eq!(positions(crlf.path(), "TODO001", true), vec![(51, 3)]);
}

// frob:ticket 01M8M8PKGCGP6TVWC4FXXEMXWE
// frob:tests crates/frob-check/src/verb.rs::sources_of
#[test]
fn a_crlf_checkout_reports_the_column_of_the_lf_checkout_on_a_short_file() {
    let lines = vec!["x=1".to_owned(), format!("# {}", marker())];
    let lf = repo("a.py", &lines, "\n", false);
    let crlf = repo("a.py", &lines, "\r\n", false);
    assert_eq!(positions(lf.path(), "TODO001", false), vec![(2, 3)]);
    assert_eq!(positions(crlf.path(), "TODO001", false), vec![(2, 3)]);
}

// frob:ticket 01M8M8PKGCGP6TVWC4FXXEMXWE
// frob:tests crates/frob-check/src/verb.rs::sources_of
#[test]
fn a_crlf_checkout_reports_the_documentation_line_of_the_lf_checkout() {
    let lines = padded("def public_thing():");
    let mut lines = lines;
    lines.push("    return 1".to_owned());
    let lf = repo("m.py", &lines, "\n", false);
    let crlf = repo("m.py", &lines, "\r\n", false);
    let want = positions(lf.path(), "DOC001", false);
    assert_eq!(want.first(), Some(&(51, 1)));
    assert_eq!(positions(crlf.path(), "DOC001", false), want);
}

// frob:ticket 01M8M8PKGCGP6TVWC4FXXEMXWE
// frob:tests crates/frob-check/src/verb.rs::sources_of
#[test]
fn a_bom_and_non_ascii_text_keep_one_position_across_line_endings() {
    let mut lines = vec!["# héllo wörld ✓".to_owned(); 30];
    lines.push(format!("# ünï {}", marker()));
    for bom in [false, true] {
        let lf = repo("u.py", &lines, "\n", bom);
        let crlf = repo("u.py", &lines, "\r\n", bom);
        let want = positions(lf.path(), "TODO001", false);
        assert_eq!(want.len(), 1, "bom={bom}");
        assert_eq!(want[0].0, 31, "bom={bom}");
        assert_eq!(positions(crlf.path(), "TODO001", false), want, "bom={bom}");
    }
}

// frob:ticket 01M8M8PKGCGP6TVWC4FXXEMXWE
// frob:tests crates/grimble-bind/src/code.rs::fold_entry
#[test]
fn an_accept_bound_to_a_function_suppresses_its_first_line_finding_on_a_crlf_checkout() {
    let mut lines = vec!["x=1".to_owned(); 40];
    lines.push("# frob:accept TODO001 because=\"fixture marker\"".to_owned());
    lines.push("def held():".to_owned());
    lines.push(format!("    # {} inside", marker()));
    lines.push("    return 1".to_owned());
    for eol in ["\n", "\r\n"] {
        let mut bare = lines.clone();
        bare.remove(40);
        let open = repo("acc.py", &bare, eol, false);
        assert_eq!(positions(open.path(), "TODO001", false).len(), 1);
        let dir = repo("acc.py", &lines, eol, false);
        assert!(
            positions(dir.path(), "TODO001", false).is_empty(),
            "eol {eol:?}: the accepted finding must be suppressed"
        );
    }
}
