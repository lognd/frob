//! The triage and scenario/rule guides only show verbs the binaries accept.
// frob:ticket 01M9PNDW035XN9WDYBQ0RY0K60

use std::path::{Path, PathBuf};
use std::process::Command;

/// The repository root (two levels above this crate).
fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Directory holding the product binaries under test.
fn bin_dir() -> PathBuf {
    let frob = assert_cmd::Command::cargo_bin("frob").expect("frob binary");
    Path::new(frob.get_program())
        .parent()
        .expect("bin dir")
        .to_path_buf()
}

/// Split a command line on spaces, keeping single- and double-quoted words whole and dropping the quotes.
// frob:ticket 01M9TRMQSGXNHGY13G14M24T2Q
fn words(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    for c in line.chars() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (None, '\'' | '"') => quote = Some(c),
            (None, ' ') => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            (Some(_) | None, c) => cur.push(c),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// The command lines of the fenced `text` blocks of `markdown` that start with `program` and a space.
// frob:ticket 01M9TRMQSGXNHGY13G14M24T2Q
fn commands(markdown: &str, program: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut inside = false;
    for line in markdown.lines() {
        if line.trim_end() == "```text" {
            inside = true;
        } else if line.trim_end() == "```" {
            inside = false;
        } else if inside
            && line.starts_with(&format!("{program} "))
            && !line.starts_with(&format!("{program} ="))
        {
            out.push(line.to_owned());
        }
    }
    out
}

/// Every command of `guide` for `program` parses: `--help` is appended and clap must accept every other word.
fn assert_commands_parse(guide: &str, program: &str, binary: &Path) -> usize {
    let text = std::fs::read_to_string(repo_root().join(guide)).expect("guide");
    let lines = commands(&text, program);
    for line in &lines {
        let mut args = words(line);
        args.remove(0);
        args.push("--help".to_owned());
        let out = Command::new(binary).args(&args).output().expect("run");
        assert!(
            out.status.success(),
            "`{line}` in {guide} is not accepted by {program}:\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    lines.len()
}

/// Each `frob` command in the triage guide names a real verb with real flags, and the guide shows the whole flow.
// frob:ticket 01M9PNDW035XN9WDYBQ0RY0K60
#[test]
fn ticket_triage_guide_commands_parse() {
    let n = assert_commands_parse(
        "docs/guides/ticket-triage.md",
        "frob",
        &bin_dir().join("frob"),
    );
    assert!(n >= 8, "the guide shows the triage verbs, found {n}");
    let text =
        std::fs::read_to_string(repo_root().join("docs/guides/ticket-triage.md")).expect("guide");
    for verb in ["accept", "duplicate", "decline", "snooze"] {
        assert!(
            text.contains(&format!("frob ticket triage {verb}")),
            "guide covers triage {verb}"
        );
    }
    for verb in ["list", "accept", "decline"] {
        assert!(
            text.contains(&format!("frob ticket proposals {verb}")),
            "guide covers proposals {verb}"
        );
    }
}

/// Each `grimble` command in the scenario and rule guide names a real verb with real flags.
// frob:ticket 01M9PNDW035XN9WDYBQ0RY0K60
#[test]
fn grimble_scenarios_and_rules_guide_commands_parse() {
    let grimble = bin_dir().join(format!("grimble{}", std::env::consts::EXE_SUFFIX));
    if !grimble.exists() {
        assert!(
            std::env::var_os("CI").is_none(),
            "grimble must be built in CI"
        );
        // A local `-p frob-cli` run does not build the siblings.
        return;
    }
    let n = assert_commands_parse(
        "docs/guides/grimble-scenarios-and-rules.md",
        "grimble",
        &grimble,
    );
    assert!(n >= 7, "the guide shows scenario and rule verbs, found {n}");
}
