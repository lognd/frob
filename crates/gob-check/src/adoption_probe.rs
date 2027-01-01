//! The fact readers behind the `ADOPT002`, `ADOPT005` and `ADOPT008` gaps (`docs/design/shared/adoption.md` section 2, slice AD8).
//!
//! Each reader is bounded and read-only: a path classification, a capped read of `.grmb` files, the
//! last hundred first-parent commits through gix, the ref names, and one small local tally file that
//! `frob check` leaves (`.frob/last-check.json`) so `frob next` never has to run a check itself.

// frob:ticket 01MB8VE73VJFRH6WVGGMVSF1RF

use std::collections::BTreeMap;
use std::path::Path;

use gob_symbols::is_test_path;
use serde::{Deserialize, Serialize};

/// Test files a repository needs before `ADOPT002` speaks (one stray test is not "tests found").
pub const MIN_TEST_FILES: usize = 3;

/// Commits read for `ADOPT005`: recent history, not the whole of it.
const HISTORY_COMMITS: usize = 100;

/// Model files read for `verified_by`, and the bytes read of each.
const MAX_MODEL_FILES: usize = 400;
const MAX_MODEL_BYTES: usize = 256 * 1024;

/// Names in an agent's `Co-Authored-By` trailer that mark the commit as agent work.
const AGENT_NAMES: &[&str] = &[
    "claude", "copilot", "codex", "gemini", "cursor", "aider", "devin",
];

/// Where `frob check` leaves its tally, relative to the repository root (local and git-ignored).
pub const TALLY_FILE: &str = ".frob/last-check.json";

/// The last whole `frob check`: how many live Error findings stood and which rule had the most.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckTally {
    /// Live Error findings (baselined ones are already muted).
    #[serde(default)]
    pub errors: usize,
    /// The rule with the most of them, ties by id; empty when there are none.
    #[serde(default)]
    pub top_rule: String,
}

impl CheckTally {
    /// The tally of the Error findings whose rule ids are `rules`.
    #[must_use]
    pub fn of<'a>(rules: impl Iterator<Item = &'a str>) -> Self {
        let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
        let mut errors = 0;
        for rule in rules {
            *counts.entry(rule).or_default() += 1;
            errors += 1;
        }
        let top = counts
            .iter()
            .max_by(|a, b| a.1.cmp(b.1).then_with(|| b.0.cmp(a.0)))
            .map(|(rule, _)| (*rule).to_owned());
        Self {
            errors,
            top_rule: top.unwrap_or_default(),
        }
    }

    /// The tally `frob check` last saved under `root`; empty when there is none.
    #[must_use]
    #[allow(
        clippy::disallowed_methods,
        reason = "the tally is a small local cache file read directly, not a walked source file"
    )]
    pub fn load(root: &Path) -> Self {
        std::fs::read_to_string(root.join(TALLY_FILE))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    /// Save the tally when it changed; a failure is logged and ignored (it only feeds an advisory).
    pub fn save(&self, root: &Path) {
        if *self == Self::load(root) {
            return;
        }
        let path = root.join(TALLY_FILE);
        let Ok(text) = serde_json::to_string_pretty(self) else {
            return;
        };
        let done = gob_fs::ensure_parent(&path)
            .and_then(|()| gob_fs::write_atomic(&path, text.as_bytes()));
        if let Err(err) = done {
            tracing::debug!(%err, "check tally not written");
        }
    }
}

/// True when `path` is a `.grmb` model file.
fn is_model(path: &str) -> bool {
    Path::new(path)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("grmb"))
}

/// True when `text` binds evidence to a test: a `verified_by` clause in a model, or a `[[evidence.runner]]` table in a config.
fn binds_evidence(text: &str) -> bool {
    text.contains("verified_by") || text.contains("[[evidence.runner]]")
}

/// True when some `.grmb` model in `files` (the first 400, capped) or a config under `root` binds evidence to a test.
#[must_use]
pub fn evidence_bound(root: &Path, files: &[String]) -> bool {
    let models = files.iter().filter(|f| is_model(f)).take(MAX_MODEL_FILES);
    let mut texts =
        models.filter_map(|f| crate::adoption::read_capped(&root.join(f), MAX_MODEL_BYTES));
    texts.any(|t| binds_evidence(&t))
        || ["frob.toml", "grimble.toml"]
            .iter()
            .filter_map(|c| crate::adoption::read_capped(&root.join(c), MAX_MODEL_BYTES))
            .any(|t| binds_evidence(&t))
}

/// What the recent history of a repository shows, for `ADOPT005`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Activity {
    /// Distinct author emails among the last hundred first-parent commits.
    pub authors: usize,
    /// True when a commit carries an agent's `Co-Authored-By` trailer.
    pub agent_trailers: bool,
    /// True when the tickets branch exists, locally or on a remote (or tickets live elsewhere by `[tickets] ref_mode`).
    pub tickets_branch: bool,
}

impl Activity {
    /// More than one author, or an agent trailer: the history is not one person typing alone.
    #[must_use]
    pub fn is_active(&self) -> bool {
        self.authors > 1 || self.agent_trailers
    }
}

/// True when a commit message carries an agent trailer (`Co-Authored-By: Claude ...`).
fn has_agent_trailer(message: &str) -> bool {
    message.lines().any(|l| {
        let l = l.trim().to_ascii_lowercase();
        l.strip_prefix("co-authored-by:")
            .is_some_and(|who| AGENT_NAMES.iter().any(|a| who.contains(a)))
    })
}

/// The `[tickets]` table of `frob.toml` at `root`, when it parses.
#[allow(
    clippy::disallowed_methods,
    reason = "reads frob.toml directly: the gap detectors run beside the walk, not as a rule"
)]
fn tickets_table(root: &Path) -> Option<toml::Table> {
    let text = std::fs::read_to_string(root.join("frob.toml")).ok()?;
    let mut doc: toml::Table = text.parse().ok()?;
    match doc.remove("tickets")? {
        toml::Value::Table(t) => Some(t),
        _ => None,
    }
}

/// The branch name `[tickets] branch` declares (default `frob-tickets`), or `None` when `ref_mode` keeps tickets off an orphan branch.
fn tickets_branch_name(root: &Path) -> Option<String> {
    let table = tickets_table(root).unwrap_or_default();
    let orphan = table
        .get("ref_mode")
        .and_then(toml::Value::as_str)
        .is_none_or(|m| m == "orphan");
    let name = table.get("branch").and_then(toml::Value::as_str);
    orphan.then(|| name.unwrap_or("frob-tickets").to_owned())
}

/// True when `repo` has a local or remote-tracking branch called `name`.
fn has_branch(repo: &gob_git::Repo, name: &str) -> bool {
    let local = repo.refs_under("refs/heads/").unwrap_or_default();
    let remote = repo.refs_under("refs/remotes/").unwrap_or_default();
    let tail = format!("/{name}");
    local.contains(name) || remote.iter().any(|r| r.ends_with(&tail))
}

/// The commit facts of `commits` (`(author, message)` pairs), with the tickets branch not yet probed.
// frob:ticket 01MB8VE73VJFRH6WVGGMVSF1RF
fn summarize_commits<'a>(commits: impl Iterator<Item = (&'a str, &'a str)> + Clone) -> Activity {
    let authors: std::collections::BTreeSet<&str> = commits
        .clone()
        .map(|(author, _)| author)
        .filter(|a| !a.is_empty())
        .collect();
    Activity {
        authors: authors.len(),
        agent_trailers: commits.into_iter().any(|(_, m)| has_agent_trailer(m)),
        tickets_branch: false,
    }
}

/// True when the history shows a team or an agent, so the tickets branch is worth looking for.
// frob:ticket 01MB8VE73VJFRH6WVGGMVSF1RF
fn should_probe_tickets_branch(activity: &Activity) -> bool {
    activity.is_active()
}

/// Read the recent history and the tickets branch of the repository at `root`; empty when there is no readable history.
// frob:ticket 01MB8VE73VJFRH6WVGGMVSF1RF
#[must_use]
pub fn read_activity(root: &Path) -> Activity {
    let Ok(repo) = gob_git::Repo::discover(root) else {
        return Activity::default();
    };
    let Ok(commits) = repo.first_parent_commits("HEAD", HISTORY_COMMITS) else {
        return Activity::default();
    };
    let mut activity = summarize_commits(
        commits
            .iter()
            .map(|c| (c.author.as_str(), c.message.as_str())),
    );
    let branch_present = tickets_branch_name(root).is_none_or(|name| has_branch(&repo, &name));
    activity.tickets_branch = should_probe_tickets_branch(&activity) && branch_present;
    activity
}

/// The facts `ADOPT002`, `ADOPT005` and `ADOPT008` read, beside the walk's own.
#[derive(Debug, Clone, Default)]
pub struct Probed {
    /// Test files by name, for `ADOPT002`.
    pub test_files: usize,
    /// `.grmb` model files, for `ADOPT002`.
    pub model_files: usize,
    /// True when a model or config binds evidence to a test; only read when tests and a model exist.
    pub evidence_bound: bool,
    /// Recent history and the tickets branch, for `ADOPT005`.
    pub activity: Activity,
    /// The last whole `frob check`, for `ADOPT008`.
    pub tally: CheckTally,
    /// True when `frob-baseline.toml` exists, for `ADOPT008`.
    pub baseline_present: bool,
}

impl Probed {
    /// Read the probed facts of the repository at `root`, given its walked `files`.
    #[must_use]
    pub fn collect(root: &Path, files: &[String]) -> Self {
        let test_files = files
            .iter()
            .filter(|f| crate::adoption::is_code(f) && is_test_path(f))
            .count();
        let model_files = files.iter().filter(|f| is_model(f)).count();
        let looks_unbound = test_files >= MIN_TEST_FILES && model_files > 0;
        Self {
            test_files,
            model_files,
            evidence_bound: looks_unbound && evidence_bound(root, files),
            activity: read_activity(root),
            tally: CheckTally::load(root),
            baseline_present: root.join("frob-baseline.toml").is_file(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/gob-check/src/adoption_probe.rs::has_agent_trailer
    #[test]
    fn an_agent_trailer_names_an_agent() {
        assert!(has_agent_trailer(
            "fix\n\nCo-Authored-By: Claude Sonnet <noreply@anthropic.com>"
        ));
        assert!(!has_agent_trailer(
            "fix\n\nCo-Authored-By: Ada Lovelace <ada@example.com>"
        ));
    }

    // frob:tests crates/gob-check/src/adoption_probe.rs::summarize_commits
    #[test]
    fn summary_counts_distinct_non_empty_authors() {
        let got = summarize_commits([("a", "x"), ("b", "y"), ("a", "z"), ("", "w")].into_iter());
        assert_eq!(got.authors, 2);
    }

    // frob:tests crates/gob-check/src/adoption_probe.rs::summarize_commits
    #[test]
    fn summary_flags_an_agent_trailer_in_any_message() {
        let msg = "f\n\nCo-Authored-By: Claude <n@a.com>";
        assert!(summarize_commits([("a", "x"), ("a", msg)].into_iter()).agent_trailers);
    }

    // frob:tests crates/gob-check/src/adoption_probe.rs::should_probe_tickets_branch
    #[test]
    fn a_quiet_history_is_not_probed() {
        assert!(!should_probe_tickets_branch(&Activity::default()));
    }

    // frob:tests crates/gob-check/src/adoption_probe.rs::should_probe_tickets_branch
    #[test]
    fn a_two_author_history_is_probed() {
        let a = Activity {
            authors: 2,
            ..Activity::default()
        };
        assert!(should_probe_tickets_branch(&a));
    }

    // frob:tests crates/gob-check/src/adoption_probe.rs::CheckTally
    #[test]
    fn the_tally_names_the_rule_with_most_errors_ties_by_id() {
        let t = CheckTally::of(["B1", "A1", "B1", "A1", "C1"].into_iter());
        assert_eq!((t.errors, t.top_rule.as_str()), (5, "A1"));
    }
}
