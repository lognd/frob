//! Checks L3 to L5 of the `commit` provider (`docs/design/frob/evidence-classes.md` 3.2).
//!
//! - **L3 in scope, substantive**: the commit adds a line that is not blank, not comment-only and
//!   not in a generated file, a lock file, `changelog.d/` or the ledger, inside the ticket's scope.
//! - **L4 still there**: at least half of those lines are in the base tip's tree, per file with
//!   renames followed.
//! - **L5 not reverted**: no later base commit says `This reverts commit <OID>`.

use std::collections::{BTreeMap, BTreeSet};

use gob_walk::{Dialect, PatternSet};

use super::Ctx;
use crate::error::{EvidenceError, Result};

/// The substantive added lines of a commit, by file.
pub(super) type AddedLines = BTreeMap<String, Vec<String>>;

/// What the checks found, for the `[commit]` block.
pub(super) struct Verdict {
    /// Substantive added lines in scope.
    pub(super) scope_lines: usize,
    /// How many are in the base tip.
    pub(super) surviving: usize,
    /// The ticket has no scope.
    pub(super) unscoped: bool,
}

// frob:ticket 01MAMTBHDXRDBZDGGVS182S5BY
/// Whether `path` is a file whose lines never count: a lock file, generated, `changelog.d/` or the ledger.
pub(super) fn excluded(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    path.starts_with("changelog.d/")
        || path.starts_with(".frob/")
        || std::path::Path::new(name)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("lock"))
        || matches!(
            name,
            "package-lock.json" | "pnpm-lock.yaml" | "go.sum" | "poetry.lock"
        )
        || path.split('/').any(|s| s == "generated")
        || name.contains(".generated.")
        || name.contains(".min.")
}

// frob:ticket 01MAMTBHDXRDBZDGGVS182S5BY
/// Whether the file is prose, where a leading `#` or `*` is content and not a comment.
fn is_prose(path: &str) -> bool {
    path.rsplit_once('.')
        .is_some_and(|(_, ext)| matches!(ext, "md" | "txt" | "rst" | "adoc"))
}

// frob:ticket 01MAMTBHDXRDBZDGGVS182S5BY
/// Whether `line` (already trimmed) is only a comment marker or a comment.
fn comment_only(line: &str) -> bool {
    line.starts_with("//")
        || line.starts_with("/*")
        || line.starts_with("*/")
        || line == "*"
        || line.starts_with("* ")
        || line == "#"
        || line.starts_with("# ")
        || line.starts_with("#!")
}

// frob:ticket 01MAMTBHDXRDBZDGGVS182S5BY
/// Whether the added `line` of `path` is substantive.
fn substantive(path: &str, line: &str) -> bool {
    let t = line.trim();
    !t.is_empty() && (is_prose(path) || !comment_only(t))
}

// frob:ticket 01MAMTBHDXRDBZDGGVS182S5BY
/// The added lines of a unified diff by file (`/dev/null` targets skipped), before any substance test.
fn added_by_file(patch: &str) -> BTreeMap<String, Vec<String>> {
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut file: Option<String> = None;
    let mut in_hunk = false;
    for line in patch.lines() {
        if line.starts_with("diff --git ") {
            (file, in_hunk) = (None, false);
        } else if line.starts_with("@@") {
            in_hunk = true;
        } else if in_hunk {
            if let (Some(p), Some(text)) = (&file, line.strip_prefix('+')) {
                out.entry(p.clone()).or_default().push(text.to_owned());
            }
        } else if let Some(rest) = line.strip_prefix("+++ ") {
            file = rest.strip_prefix("b/").map(str::to_owned);
        }
    }
    out
}

// frob:ticket 01MAMTBHDXRDBZDGGVS182S5BY
/// The substantive added lines of `patch` outside excluded files.
pub(super) fn substantive_lines(patch: &str) -> AddedLines {
    added_by_file(patch)
        .into_iter()
        .filter(|(path, _)| !excluded(path))
        .map(|(path, lines)| {
            let kept = lines
                .into_iter()
                .filter(|l| substantive(&path, l))
                .collect();
            (path, kept)
        })
        .filter(|(_, lines): &(String, Vec<String>)| !lines.is_empty())
        .collect()
}

// frob:ticket 01MAMTBHDXRDBZDGGVS182S5BY
/// A matcher for the scope globs: each glob, and everything below it when it has no glob characters.
fn scope_matcher(scope: &[String]) -> Result<PatternSet> {
    let mut globs = Vec::new();
    for g in scope {
        globs.push(g.clone());
        if !g.contains(['*', '?', '[', '{']) {
            globs.push(format!("{}/**", g.trim_end_matches('/')));
        }
    }
    PatternSet::new(globs, Dialect::PathSegments).map_err(|e| {
        EvidenceError::BadReference(format!("a scope glob of the ticket is invalid: {e}"))
    })
}

// frob:ticket 01MAMTBHDXRDBZDGGVS182S5BY
/// L3: the lines of `all` inside `scope` (all of them when the ticket has no scope), or the off-scope refusal.
pub(super) fn in_scope(commit: &str, scope: &[String], all: AddedLines) -> Result<AddedLines> {
    if scope.is_empty() {
        return Ok(all);
    }
    let matcher = scope_matcher(scope)?;
    let kept: AddedLines = all
        .into_iter()
        .filter(|(path, _)| matcher.is_match(path.as_str()))
        .collect();
    if kept.is_empty() {
        return Err(EvidenceError::CommitOffScope {
            commit: commit.to_owned(),
            scope: scope.join(", "),
        });
    }
    Ok(kept)
}

// frob:ticket 01MAMTBHDXRDBZDGGVS182S5BY
/// Where each path the commit touched is at the tip: `None` for a deleted file, the new path for a rename.
fn tip_paths(ctx: &Ctx<'_>, commit: &str) -> Result<BTreeMap<String, Option<String>>> {
    let text = ctx.probe.out(&[
        "-c",
        "core.quotepath=off",
        "diff",
        "--name-status",
        "-M",
        "--no-color",
        commit,
        &ctx.base,
    ])?;
    let mut moved = BTreeMap::new();
    for line in text.lines() {
        let mut cols = line.split('\t');
        match (cols.next(), cols.next(), cols.next()) {
            (Some(s), Some(old), Some(new)) if s.starts_with('R') => {
                moved.insert(old.to_owned(), Some(new.to_owned()));
            }
            (Some("D"), Some(old), None) => {
                moved.insert(old.to_owned(), None);
            }
            _ => {}
        }
    }
    Ok(moved)
}

// frob:ticket 01MAMTBHDXRDBZDGGVS182S5BY
/// The trimmed lines of `path` at the base tip; empty when the file is not there.
fn tip_lines(ctx: &Ctx<'_>, path: &str) -> BTreeSet<String> {
    ctx.probe
        .out(&["show", &format!("{}:{path}", ctx.base)])
        .map(|t| t.lines().map(|l| l.trim().to_owned()).collect())
        .unwrap_or_default()
}

// frob:ticket 01MAMTBHDXRDBZDGGVS182S5BY
/// L4: how many of `lines` are in the base tip's tree.
pub(super) fn surviving(ctx: &Ctx<'_>, commit: &str, lines: &AddedLines) -> Result<usize> {
    let moved = tip_paths(ctx, commit)?;
    let mut count = 0;
    for (path, added) in lines {
        let at_tip = match moved.get(path) {
            Some(Some(new)) => new,
            Some(None) => continue,
            None => path,
        };
        let present = tip_lines(ctx, at_tip);
        count += added.iter().filter(|l| present.contains(l.trim())).count();
    }
    Ok(count)
}

// frob:ticket 01MAMTBHDXRDBZDGGVS182S5BY
/// L5: the base commit whose message says `This reverts commit <commit>`, if any.
pub(super) fn reverted_by(ctx: &Ctx<'_>, commit: &str) -> Result<Option<String>> {
    let range = format!("{commit}..{}", ctx.base);
    let grep = format!(
        "--grep=This reverts commit {}",
        &commit[..commit.len().min(12)]
    );
    let hit = ctx.probe.out(&[
        "log",
        "--no-color",
        "--fixed-strings",
        "--max-count=1",
        "--format=%H",
        &grep,
        &range,
    ])?;
    Ok(hit
        .lines()
        .next()
        .map(str::to_owned)
        .filter(|s| !s.is_empty()))
}

// frob:ticket 01MAMTBHDXRDBZDGGVS182S5BY
/// The backtick-quoted tokens of `text` that could name a path: no whitespace, no call or path-separator oddities.
fn quoted_tokens(text: &str) -> Vec<String> {
    let parts: Vec<&str> = text.split('`').collect();
    let closed = parts.len().saturating_sub(1);
    parts
        .into_iter()
        .take(closed)
        .skip(1)
        .step_by(2)
        .map(str::trim)
        .filter(|t| !t.is_empty() && !t.contains(char::is_whitespace) && !t.contains("::"))
        .map(str::to_owned)
        .collect()
}

// frob:ticket 01MAMTBHDXRDBZDGGVS182S5BY
/// Whether `path` is a file tracked at the base tip.
fn tracked_at_base(ctx: &Ctx<'_>, path: &str) -> bool {
    ctx.probe
        .out(&["ls-tree", "-r", "--name-only", &ctx.base, "--", path])
        .is_ok_and(|t| t.lines().any(|l| l == path))
}

// frob:ticket 01MAMTBHDXRDBZDGGVS182S5BY
/// The tracked paths the criteria `texts` quote in backticks.
pub(super) fn quoted_paths(ctx: &Ctx<'_>, texts: &[String]) -> Vec<String> {
    let mut paths: Vec<String> = texts
        .iter()
        .flat_map(|t| quoted_tokens(t))
        .filter(|t| tracked_at_base(ctx, t))
        .collect();
    paths.sort();
    paths.dedup();
    paths
}

// frob:ticket 01MAMTBHDXRDBZDGGVS182S5BY
/// L3: every tracked path a criterion quotes is among the files `commit` touched.
fn quoted_in_diff(ctx: &Ctx<'_>, commit: &str, quoted: &[String]) -> Result<()> {
    if quoted.is_empty() {
        return Ok(());
    }
    let touched = ctx.probe.paths(commit)?;
    match quoted.iter().find(|q| !touched.contains(q)) {
        Some(path) => Err(EvidenceError::CommitMissesQuoted {
            commit: commit.to_owned(),
            path: path.clone(),
        }),
        None => Ok(()),
    }
}

// frob:ticket 01MAMTBHDXRDBZDGGVS182S5BY
/// Checks L3 to L5 for `commit` against the ticket's `scope` and the tracked paths its criteria `quoted`.
pub(super) fn run(
    ctx: &Ctx<'_>,
    commit: &str,
    scope: &[String],
    quoted: &[String],
) -> Result<Verdict> {
    let all = substantive_lines(&ctx.probe.patch(commit)?);
    let lines = in_scope(commit, scope, all)?;
    quoted_in_diff(ctx, commit, quoted)?;
    if let Some(by) = reverted_by(ctx, commit)? {
        return Err(EvidenceError::CommitReverted {
            commit: commit.to_owned(),
            base: ctx.base.clone(),
            by,
        });
    }
    let total: usize = lines.values().map(Vec::len).sum();
    let alive = surviving(ctx, commit, &lines)?;
    if total > 0 && alive * 2 < total {
        return Err(EvidenceError::CommitGone {
            commit: commit.to_owned(),
            base: ctx.base.clone(),
            surviving: alive,
            total,
        });
    }
    Ok(Verdict {
        scope_lines: total,
        surviving: alive,
        unscoped: scope.is_empty(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01MAMTBHDXRDBZDGGVS182S5BY
    // frob:tests crates/frob-evidence/src/commit/checks.rs::substantive_lines
    #[test]
    fn blank_comment_lock_and_fragment_lines_are_not_substantive() {
        let patch = "diff --git a/src/a.rs b/src/a.rs\n--- a/src/a.rs\n+++ b/src/a.rs\n@@ -1 +1,5 @@\n+\n+// note\n+let x = 1;\n+++ not a header\n+#[test]\ndiff --git a/Cargo.lock b/Cargo.lock\n--- a/Cargo.lock\n+++ b/Cargo.lock\n@@ -1 +1 @@\n+name = \"x\"\n";
        let got = substantive_lines(patch);
        assert_eq!(got.len(), 1);
        assert_eq!(
            got["src/a.rs"],
            ["let x = 1;", "++ not a header", "#[test]"]
        );
    }

    // frob:ticket 01MAMTBHDXRDBZDGGVS182S5BY
    // frob:tests crates/frob-evidence/src/commit/checks.rs::quoted_tokens
    #[test]
    fn only_backticked_tokens_without_spaces_or_symbol_paths_can_name_a_file() {
        assert_eq!(
            quoted_tokens("`src/a.rs` reads `b c` and `x::y` and `docs/d.md`."),
            ["src/a.rs", "docs/d.md"]
        );
        assert!(quoted_tokens("no ticks `open").is_empty());
    }

    // frob:ticket 01MAMTBHDXRDBZDGGVS182S5BY
    // frob:tests crates/frob-evidence/src/commit/checks.rs::in_scope
    #[test]
    fn scope_keeps_files_below_a_plain_path_and_refuses_when_none_match() {
        let mut all = AddedLines::new();
        all.insert("crates/x/src/a.rs".into(), vec!["a".into()]);
        all.insert("docs/b.md".into(), vec!["b".into()]);
        let kept = in_scope("c", &["crates/x".into()], all.clone()).expect("in scope");
        assert_eq!(kept.keys().collect::<Vec<_>>(), ["crates/x/src/a.rs"]);
        assert!(matches!(
            in_scope("c", &["other/**".into()], all),
            Err(EvidenceError::CommitOffScope { .. })
        ));
    }
}
