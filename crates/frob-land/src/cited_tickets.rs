//! Pre-push gate: every `frob:ticket` id the branch adds must exist in a ledger
//! (frob:ticket 01M7BR4JX3EZVXK1A6JD49NB6Q).
//!
//! A citation of a ticket no ledger holds is a dangling reference that landing would bake into
//! the code branch. [`cited_in_diff`] extracts the ids from the added lines of a diff and [`gate`]
//! asks [`frob_ledger::Ledger::cited_ticket_issues`] about them. The refusal carries no waiver path:
//! the only remedy is to recover or push the ticket.

use std::path::Path;

use frob_ledger::Ledger;
use gob_git::Repo;

use crate::error::{LandError, needs_action};
use crate::git::git;

/// The directive whose argument is a ticket id.
const DIRECTIVE: &str = "frob:ticket";

// frob:ticket 01M91ZM26S1FT4WDMTPZ6PS07H
/// Where a `-U0` unified diff's cursor is: between hunks, or inside one with lines still owed.
#[derive(Debug, Default, Clone, Copy)]
struct Hunk {
    /// Old-side lines the current hunk has not yet shown.
    old_left: u64,
    /// New-side lines the current hunk has not yet shown.
    new_left: u64,
    /// New-side line number of the next added line.
    line_no: u64,
}

impl Hunk {
    /// True while the hunk header's line counts promise more lines: they are content, never headers.
    fn open(self) -> bool {
        self.old_left > 0 || self.new_left > 0
    }
}

/// Parse `@@ -a[,b] +c[,d] @@` into the hunk it opens; counts default to one.
fn hunk_header(h: &str) -> Option<Hunk> {
    let mut parts = h.strip_prefix("@@ -")?.split(' ');
    let old = parts.next()?;
    let new = parts.next()?.strip_prefix('+')?;
    let count = |range: &str| -> Option<u64> {
        range
            .split_once(',')
            .map_or(Some(1), |(_, n)| n.parse().ok())
    };
    let start = new.split(',').next()?.parse().ok()?;
    Some(Hunk {
        old_left: count(old)?,
        new_left: count(new)?,
        line_no: start,
    })
}

/// The file a `+++ ` header line names, when it is a plain `b/` path (`None` for `/dev/null` or a quoted path).
fn header_file(line: &str) -> Option<String> {
    // git ends a header path holding a space with a tab.
    line.strip_prefix("+++ b/")
        .map(|p| p.trim_end_matches('\t').to_owned())
}

// frob:ticket 01M91ZM26S1FT4WDMTPZ6PS07H
/// `(path:line, id)` pairs for each `frob:ticket <id>` citation on an added line of a `-U0` diff
/// produced with `--src-prefix=a/ --dst-prefix=b/`.
///
/// File headers are read only outside a hunk: the `@@` counts say how many lines belong to it, so
/// an added line that reads `+++ b/other` is content and cannot retarget the file.
pub(crate) fn cited_in_diff(diff: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut file: Option<String> = None;
    let mut hunk = Hunk::default();
    for line in diff.lines() {
        if hunk.open() {
            if let Some(added) = line.strip_prefix('+') {
                hunk.new_left = hunk.new_left.saturating_sub(1);
                if let Some(f) = &file {
                    out.extend(
                        ids_in(added)
                            .into_iter()
                            .map(|id| (format!("{f}:{}", hunk.line_no), id)),
                    );
                }
                hunk.line_no += 1;
            } else if line.starts_with('-') {
                hunk.old_left = hunk.old_left.saturating_sub(1);
            } else if line.starts_with(' ') {
                hunk.old_left = hunk.old_left.saturating_sub(1);
                hunk.new_left = hunk.new_left.saturating_sub(1);
                hunk.line_no += 1;
            }
        } else if line.starts_with("diff --git ") || line.starts_with("+++ ") {
            file = header_file(line);
        } else if let Some(h) = hunk_header(line) {
            hunk = h;
        }
    }
    out
}

/// Every token following a `frob:ticket` directive on one line.
fn ids_in(line: &str) -> Vec<String> {
    line.match_indices(DIRECTIVE)
        .filter_map(|(i, _)| {
            let tok: String = line[i + DIRECTIVE.len()..]
                .trim_start()
                .chars()
                .take_while(char::is_ascii_alphanumeric)
                .collect();
            (!tok.is_empty()).then_some(tok)
        })
        .collect()
}

// frob:ticket 01M91ZM26S1FT4WDMTPZ6PS07H
/// The `-U0` diff of `range` with fixed `a/` and `b/` prefixes and unquoted non-ASCII paths, whatever
/// `diff.noprefix`, `diff.mnemonicPrefix` and `core.quotePath` say.
fn added_diff(repo: &Repo, wt_path: &Path, range: &str) -> Result<String, LandError> {
    let run = git(
        repo,
        wt_path,
        &[
            "-c",
            "core.quotePath=false",
            "diff",
            "-U0",
            "--no-color",
            "--no-ext-diff",
            "--no-renames",
            "--src-prefix=a/",
            "--dst-prefix=b/",
            range,
        ],
    )?;
    if run.ok() {
        Ok(run.stdout)
    } else {
        Err(LandError::Config(format!(
            "git diff {range} failed: {}",
            run.text
        )))
    }
}

/// Refuse when the branch cites a ticket that exists in no ledger.
///
/// # Errors
///
/// A `E-LAND-CITED-MISSING` refusal naming each dangling citation, or a git/ledger read failure.
pub(crate) fn gate(
    repo: &Repo,
    wt_path: &Path,
    base_ref: &str,
    ledger: &Ledger,
) -> Result<(), LandError> {
    let range = format!("{base_ref}...HEAD");
    let diff = added_diff(repo, wt_path, &range)?;
    let cited = cited_in_diff(&diff);
    tracing::debug!(count = cited.len(), "ticket citations found in the diff");
    let pairs: Vec<(&str, &str)> = cited
        .iter()
        .map(|(a, b)| (a.as_str(), b.as_str()))
        .collect();
    let issues = ledger
        .cited_ticket_issues(&pairs)
        .map_err(|e| LandError::Config(e.to_string()))?;
    if issues.is_empty() {
        return Ok(());
    }
    let msg = issues
        .iter()
        .map(|i| format!("{}: {}", i.code, i.message))
        .collect::<Vec<_>>()
        .join("; ");
    tracing::error!(
        issues = issues.len(),
        "land blocked by dangling ticket citations"
    );
    Err(needs_action(
        "E-LAND-CITED-MISSING",
        msg,
        "frob ticket doctor",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/frob-land/src/cited_tickets.rs::cited_in_diff
    #[test]
    fn extracts_ids_from_added_lines_only() {
        let diff = "+++ b/a.rs\n@@ -1,0 +5,2 @@\n+// frob:ticket 01M7BR4JX3EZVXK1A6JD49NB6Q\n+fn x() {}\n-// frob:ticket 01M7BR4JX3EZVXK1A6JD49NB6R\n";
        let got = cited_in_diff(diff);
        assert_eq!(
            got,
            vec![("a.rs:5".to_owned(), "01M7BR4JX3EZVXK1A6JD49NB6Q".to_owned())]
        );
    }

    // frob:tests crates/frob-land/src/cited_tickets.rs::cited_in_diff
    #[test]
    fn ignores_deleted_files_and_bare_directive() {
        let diff = "+++ /dev/null\n+// frob:ticket 01M7BR4JX3EZVXK1A6JD49NB6Q\n+++ b/b.rs\n@@ -0,0 +1 @@\n+// frob:ticket\n";
        assert!(cited_in_diff(diff).is_empty());
    }

    // frob:ticket 01M91ZM26S1FT4WDMTPZ6PS07H
    // frob:tests crates/frob-land/src/cited_tickets.rs::cited_in_diff
    #[test]
    fn an_added_header_lookalike_does_not_retarget_the_file() {
        let diff = "diff --git a/real.rs b/real.rs\n--- a/real.rs\n+++ b/real.rs\n@@ -0,0 +1,3 @@\n+++ b/other.rs\n+--- a/x\n+// frob:ticket 01M7BR4JX3EZVXK1A6JD49NB6Q\n";
        assert_eq!(
            cited_in_diff(diff),
            vec![(
                "real.rs:3".to_owned(),
                "01M7BR4JX3EZVXK1A6JD49NB6Q".to_owned()
            )]
        );
    }

    // frob:ticket 01M91ZM26S1FT4WDMTPZ6PS07H
    // frob:tests crates/frob-land/src/cited_tickets.rs::cited_in_diff
    #[test]
    fn a_second_hunk_and_a_second_file_are_read_after_the_first_closes() {
        let diff = "diff --git a/a b/a\n+++ b/a\n@@ -1 +1 @@\n-old\n+// frob:ticket AAA\n@@ -9,0 +10 @@\n+// frob:ticket BBB\n\\ No newline at end of file\ndiff --git a/b b/b\n+++ b/b\n@@ -0,0 +1 @@\n+// frob:ticket CCC\n";
        let got = cited_in_diff(diff);
        let at = |p: &str, id: &str| (p.to_owned(), id.to_owned());
        assert_eq!(
            got,
            vec![at("a:1", "AAA"), at("a:10", "BBB"), at("b:1", "CCC")]
        );
    }

    fn run(repo: &Repo, dir: &Path, args: &[&str]) {
        let r = git(repo, dir, args).expect("spawn git");
        assert!(r.ok(), "git {args:?}: {}", r.text);
    }

    // frob:ticket 01M91ZM26S1FT4WDMTPZ6PS07H
    // frob:tests crates/frob-land/src/cited_tickets.rs::cited_in_diff
    #[test]
    fn non_ascii_paths_and_noprefix_config_still_name_the_file() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let (d, repo) = (tmp.path(), Repo::init(tmp.path()).expect("init"));
        for kv in [
            ["user.name", "T"],
            ["user.email", "t@example.com"],
            ["diff.noprefix", "true"],
        ] {
            run(&repo, d, &["config", kv[0], kv[1]]);
        }
        run(&repo, d, &["checkout", "-q", "-b", "dev"]);
        std::fs::write(d.join("seed.txt"), "x\n").expect("seed");
        run(&repo, d, &["add", "seed.txt"]);
        run(&repo, d, &["commit", "-q", "-m", "seed"]);
        let name = "caf\u{e9}.rs";
        std::fs::write(d.join(name), "// frob:ticket 01M7BR4JX3EZVXK1A6JD49NB6Q\n").expect("file");
        run(&repo, d, &["add", name]);
        run(&repo, d, &["commit", "-q", "-m", "feature"]);
        run(&repo, d, &["branch", "base", "HEAD~1"]);
        let diff = added_diff(&repo, d, "base...HEAD").expect("diff");
        assert_eq!(
            cited_in_diff(&diff),
            vec![(format!("{name}:1"), "01M7BR4JX3EZVXK1A6JD49NB6Q".to_owned())]
        );
    }
}
