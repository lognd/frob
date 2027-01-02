//! A replay of DUP007 over this repo's own git history: the backtest `smell-litmus-research.md` asks for.
//!
//! The test is `#[ignore]`: it checks out many commits and folds the whole tree at each, so it is slow. Run it by hand:
//!
//! ```text
//! DUP007_BT_SCRATCH=C:/t/bt-scratch DUP007_BT_SAMPLE=20 \
//!   cargo test -p grimble-check --test it dup007_backtest -- --ignored --nocapture
//! ```
//!
//! Knobs (environment): `DUP007_BT_SCRATCH` (required: a directory that does not exist yet, used for a detached git
//! worktree that is removed at the end), `DUP007_BT_REPO` (source repo, default this workspace), `DUP007_BT_TIP` (newest
//! commit to sample from, default `HEAD`), `DUP007_BT_SAMPLE` (commits replayed, default 20), `DUP007_BT_POOL` (how many
//! recent non-merge commits the sample is spread over, default 500), `DUP007_BT_WINDOW` (follow-up window in later
//! non-merge commits, default 50) and `DUP007_BT_OUT` (a file that receives the markdown report).
//!
//! For each sampled commit C that changes a Rust file, DUP007 runs with the base C^ exactly as `grimble check --base`
//! does: the head is the tree at C, the changed set is the diff C^..C. Each fired finding is then followed for the next
//! `WINDOW` non-merge commits after C on the way to the tip. The litmus: the finding is confirmed when a sibling of the
//! flagged clone was touched in the window (its body text changed, or it was removed, which is a merge of the clones).

// frob:ticket 01MBA6Z28ZNPEQR4Y7J1CQQ4JN

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Instant;

use grimble_arch::{
    ArchReport, CloneAloneFacts, CloneUnit, analyze_clone_alone, clone_alone_facts,
};

/// Read a numeric knob from the environment.
fn knob(name: &str, default: usize) -> usize {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

/// Run git in `dir` and return its stdout, `None` on a non-zero exit.
fn git(dir: &Path, args: &[&str]) -> Option<String> {
    let runner = gob_exec::Runner::new(gob_exec::Limits::default());
    let out = gob_git::run_git(&runner, dir, args, &gob_git::GitOpts::default()).ok()?;
    out.ok().then_some(out.stdout)
}

/// The non-empty lines of git's stdout.
fn lines(text: Option<String>) -> Vec<String> {
    text.unwrap_or_default()
        .lines()
        .filter(|l| !l.is_empty())
        .map(str::to_owned)
        .collect()
}

/// The text of every `fn name` in `text` (whitespace folded), joined: changes when any same-named function changes.
fn fn_text(text: &str, name: &str) -> String {
    let needle = format!("fn {name}");
    let mut out = String::new();
    let mut from = 0;
    while let Some(at) = text[from..].find(&needle) {
        let start = from + at;
        from = start + needle.len();
        let after = text[from..].chars().next();
        if after.is_some_and(|c| c.is_alphanumeric() || c == '_') {
            continue;
        }
        let Some(open) = text[start..].find(['{', ';']).map(|o| start + o) else {
            continue;
        };
        if text.as_bytes()[open] == b';' {
            continue;
        }
        let mut depth = 0_i32;
        let mut end = text.len();
        for (i, c) in text[open..].char_indices() {
            match c {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        end = open + i + 1;
                        break;
                    }
                }
                _ => {}
            }
        }
        out.push_str(
            &text[start..end]
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" "),
        );
        out.push('\n');
        from = end;
    }
    out
}

/// The simple function name of a unit (`a.rs::Type::f` is `f`).
fn simple(name: &str) -> &str {
    name.rsplit("::").next().unwrap_or(name)
}

/// One fired finding and its follow-up.
struct Row {
    commit: String,
    flagged: String,
    siblings: Vec<String>,
    /// `Some(n)`: the first later commit (n commits after C) that touched a sibling; `None` untouched in the window.
    touched_after: Option<usize>,
    /// The sibling no longer exists at that commit.
    removed: bool,
}

/// The classes of `facts` with exactly one changed member and at least one unchanged one (the DUP007 decision).
fn fired(facts: &CloneAloneFacts) -> Vec<(&CloneUnit, Vec<&CloneUnit>)> {
    let mut classes: BTreeMap<u128, Vec<&CloneUnit>> = BTreeMap::new();
    for u in &facts.units {
        classes.entry(u.base_shape).or_default().push(u);
    }
    let mut out = Vec::new();
    for members in classes.into_values() {
        let changed: Vec<&CloneUnit> = members.iter().copied().filter(|u| u.changed).collect();
        let rest: Vec<&CloneUnit> = members.iter().copied().filter(|u| !u.changed).collect();
        if let [one] = changed[..]
            && !rest.is_empty()
        {
            out.push((one, rest));
        }
    }
    out
}

/// Follow `flagged`'s siblings through `later` (commits after `commit`, oldest first).
fn follow(
    repo: &Path,
    commit: &str,
    later: &[String],
    siblings: &[&CloneUnit],
) -> (Option<usize>, bool) {
    let at = |rev: &str, s: &CloneUnit| -> String {
        let text = git(repo, &["show", &format!("{rev}:{}", s.file)]).unwrap_or_default();
        fn_text(&text, simple(&s.name))
    };
    let before: Vec<String> = siblings.iter().map(|s| at(commit, s)).collect();
    for (i, rev) in later.iter().enumerate() {
        for (s, old) in siblings.iter().zip(&before) {
            let now = at(rev, s);
            if &now != old {
                return (Some(i + 1), now.is_empty());
            }
        }
    }
    (None, false)
}

/// Counters of the replay.
#[derive(Default)]
struct Tally {
    run: usize,
    with_classes: usize,
    mismatch: usize,
}

/// Replay DUP007 at `commit` (base `commit^`) in the worktree `scratch`, push the fired findings into `rows`.
fn replay(
    repo: &Path,
    scratch: &Path,
    tip: &str,
    commit: &str,
    window: usize,
    rows: &mut Vec<Row>,
    tally: &mut Tally,
) {
    if git(scratch, &["checkout", "-q", "--detach", commit]).is_none() {
        return;
    }
    let parent = format!("{commit}^");
    let changed: BTreeSet<String> = lines(git(scratch, &["diff", "--name-only", &parent, commit]))
        .into_iter()
        .collect();
    let entries = grimble_check::walk_repo(scratch).expect("walk");
    let code = grimble_bind::code::Code::build(scratch, &entries);
    let graph = grimble_bind::edges::build_graph(scratch, &code);
    let read = |p: &str| gob_fs::read_optional(&scratch.join(p)).ok().flatten();
    let read_base = |p: &str| git(scratch, &["show", &format!("{parent}:{p}")]);
    let min_tokens = usize::try_from(grimble_arch::DUP_MIN_TOKENS).unwrap_or(25);
    let facts = clone_alone_facts(&graph, &read, &read_base, min_tokens, &changed);
    let mut report = ArchReport::default();
    analyze_clone_alone(&facts, &mut report);
    let found = fired(&facts);
    tally.mismatch += usize::from(found.len() != report.findings.len());
    tally.run += 1;
    tally.with_classes += usize::from(report.subjects.values().any(|n| *n > 0));
    let range = format!("{commit}..{tip}");
    let max = format!("--max-count={window}");
    let later = lines(git(
        repo,
        &[
            "rev-list",
            "--no-merges",
            "--reverse",
            "--ancestry-path",
            &max,
            &range,
        ],
    ));
    for (one, sibs) in found {
        let (touched_after, removed) = follow(repo, commit, &later, &sibs);
        rows.push(Row {
            commit: commit[..10.min(commit.len())].to_owned(),
            flagged: format!("{} ({})", one.name, one.file),
            siblings: sibs
                .iter()
                .map(|s| format!("{} ({})", s.name, s.file))
                .collect(),
            touched_after,
            removed,
        });
    }
}

/// The markdown report of a replay; `pool` is (commits in the pool, of those touching Rust).
fn render(rows: &[Row], tally: &Tally, pool: (usize, usize), window: usize, secs: u64) -> String {
    let confirmed = rows.iter().filter(|r| r.touched_after.is_some()).count();
    let mut md = String::new();
    writeln!(md, "| metric | value |\n|---|---|").ok();
    writeln!(md, "| pool (recent non-merge commits) | {} |", pool.0).ok();
    writeln!(md, "| of those touching Rust | {} |", pool.1).ok();
    writeln!(md, "| commits replayed | {} |", tally.run).ok();
    writeln!(
        md,
        "| commits with a clone class in the changed files' tree | {} |",
        tally.with_classes
    )
    .ok();
    writeln!(md, "| fired findings | {} |", rows.len()).ok();
    writeln!(
        md,
        "| confirmed (sibling touched within {window} later commits) | {confirmed} |"
    )
    .ok();
    writeln!(
        md,
        "| confirmed by removal of the sibling | {} |",
        rows.iter().filter(|r| r.removed).count()
    )
    .ok();
    writeln!(
        md,
        "| engine and replay disagreed on the count (must be 0) | {} |",
        tally.mismatch
    )
    .ok();
    writeln!(md, "| wall time (s) | {secs} |\n").ok();
    writeln!(md, "| commit | flagged unit | siblings | sibling touched after (commits) | removed |\n|---|---|---|---|---|").ok();
    for r in rows {
        let t = r
            .touched_after
            .map_or_else(|| "no".to_owned(), |n| n.to_string());
        writeln!(
            md,
            "| {} | {} | {} | {t} | {} |",
            r.commit,
            r.flagged,
            r.siblings.join("; "),
            r.removed
        )
        .ok();
    }
    md
}

/// Replay DUP007 over a sample of this repo's history and print the report.
// frob:tests crates/grimble-arch/src/clone_alone_facts.rs::clone_alone_facts
// frob:tests crates/grimble-arch/src/clone_alone.rs::analyze_clone_alone
#[test]
#[ignore = "slow: folds the whole tree at every sampled commit; set DUP007_BT_SCRATCH and run with --ignored"]
fn dup007_replays_over_this_repos_history() {
    let Some(scratch) = std::env::var_os("DUP007_BT_SCRATCH").map(PathBuf::from) else {
        println!("DUP007_BT_SCRATCH is not set; nothing to do");
        return;
    };
    let repo = std::env::var_os("DUP007_BT_REPO").map_or_else(
        || Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."),
        PathBuf::from,
    );
    let tip = std::env::var("DUP007_BT_TIP").unwrap_or_else(|_| "HEAD".to_owned());
    let (sample, pool, window) = (
        knob("DUP007_BT_SAMPLE", 20),
        knob("DUP007_BT_POOL", 500),
        knob("DUP007_BT_WINDOW", 50),
    );
    let started = Instant::now();

    // The pool: recent non-merge commits that touch a Rust file, newest first, spread evenly into the sample.
    let recent = lines(git(
        &repo,
        &[
            "rev-list",
            "--no-merges",
            &format!("--max-count={pool}"),
            &tip,
        ],
    ));
    let rust_touching: Vec<String> = recent
        .iter()
        .filter(|c| {
            lines(git(
                &repo,
                &["diff-tree", "--no-commit-id", "--name-only", "-r", c],
            ))
            .iter()
            .any(|f| Path::new(f).extension().is_some_and(|e| e == "rs"))
        })
        .cloned()
        .collect();
    let step = (rust_touching.len() / sample.max(1)).max(1);
    let picked: Vec<&String> = rust_touching.iter().step_by(step).take(sample).collect();

    let tree = scratch.to_string_lossy().into_owned();
    assert!(
        git(&repo, &["worktree", "add", "-q", "--detach", &tree, &tip]).is_some(),
        "cannot create the scratch worktree at {tree}"
    );
    let mut rows: Vec<Row> = Vec::new();
    let mut tally = Tally::default();
    for commit in &picked {
        replay(&repo, &scratch, &tip, commit, window, &mut rows, &mut tally);
    }
    drop(git(&repo, &["worktree", "remove", "--force", &tree]));

    let md = render(
        &rows,
        &tally,
        (recent.len(), rust_touching.len()),
        window,
        started.elapsed().as_secs(),
    );
    println!("{md}");
    if let Some(out) = std::env::var_os("DUP007_BT_OUT") {
        std::fs::write(out, &md).expect("write report");
    }
    assert_eq!(
        tally.mismatch, 0,
        "the replayed grouping must match analyze_clone_alone"
    );
}

#[cfg(test)]
mod unit {
    use super::*;

    // frob:tests crates/grimble-check/tests/it/dup007_backtest.rs::fn_text
    #[test]
    fn fn_text_folds_whitespace_and_skips_longer_names() {
        let text = "fn f(a: i32) {\n  a + 1\n}\nfn fx() { 2 }\n";
        assert_eq!(fn_text(text, "f"), "fn f(a: i32) { a + 1 }\n");
        assert_eq!(fn_text("fn g();", "g"), "");
    }
}
