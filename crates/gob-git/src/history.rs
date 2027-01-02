//! The shared deterministic history layer (T1 of docs/design/shared/smell-litmus-research.md, section 3.0).
//!
//! Git output parsing and window building are pure functions over text; only [`Repo::history_window`] runs git.
//! The window is anchored at a merge-base (so the change under review is never inside its own window), counts a
//! ticket (else a commit) once as a transaction, drops noise paths, bulk transactions and release subjects, follows
//! renames to current paths, and reports [`HistoryWindow::Unresolved`] on a shallow clone that is too short.
// frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
// frob:ticket 01MB9EGDJXPY5WDX75EJ1QPVQP

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::{GitError, GitOpts, Oid, Repo};

/// Reason reported when a shallow clone holds fewer than `window` transactions.
pub const REASON_SHALLOW: &str = "history-shallow";

/// Path prefixes that are generated aggregates, never counted (doc 3.0 "Noise").
pub const DEFAULT_NOISE: &[&str] = &[
    "docs/reference/",
    "crates/frob/embedded/",
    "frob.lock",
    "Cargo.lock",
    "changelog.d/",
];

/// Subject prefixes of commits that are never counted.
pub const DEFAULT_SKIP_SUBJECTS: &[&str] = &["ack:", "chore(release)"];

/// Fix scopes that are repairs of tooling, not bugs (HIST004 ignores `fix(ci)` and the like).
pub const DEFAULT_FIX_SCOPES_IGNORED: &[&str] = &["ci", "tests", "lint", "clippy", "fmt"];

/// Knobs of the layer (the `[history]` config keys of the design).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryOpts {
    /// Transactions kept, newest first.
    pub window: usize,
    /// A transaction touching more files than this (after noise removal) is bulk and dropped.
    pub max_files: usize,
    /// A transaction touching more units than this is bulk and dropped.
    pub max_units: usize,
    /// Extra path prefixes to ignore, on top of [`DEFAULT_NOISE`].
    pub exclude: Vec<String>,
    /// Subject prefixes to ignore, replacing [`DEFAULT_SKIP_SUBJECTS`].
    pub skip_subjects: Vec<String>,
    /// Scopes whose `fix` subjects are not counted as bug fixes (`[history] fix_scopes_ignored`).
    pub fix_scopes_ignored: Vec<String>,
}

impl Default for HistoryOpts {
    fn default() -> Self {
        Self {
            window: 2000,
            max_files: 40,
            max_units: 10,
            exclude: Vec::new(),
            skip_subjects: DEFAULT_SKIP_SUBJECTS
                .iter()
                .map(|s| (*s).to_owned())
                .collect(),
            fix_scopes_ignored: DEFAULT_FIX_SCOPES_IGNORED
                .iter()
                .map(|s| (*s).to_owned())
                .collect(),
        }
    }
}

/// One path change of a commit.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PathChange {
    /// Added, modified or deleted.
    Touch(String),
    /// Renamed or copied from `from` to `to`.
    Rename {
        /// Old path.
        from: String,
        /// New path.
        to: String,
    },
}

/// One commit as read from `git log`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawCommit {
    /// Commit id.
    pub sha: String,
    /// Author email through `.mailmap` (`%aE`).
    pub author: String,
    /// First line of the message.
    pub subject: String,
    /// Author date in seconds since the epoch (`%at`); a cherry-pick keeps it, a new commit gets its own.
    pub author_time: i64,
    /// Parent commit ids (`%P`).
    pub parents: Vec<String>,
    /// Path changes.
    pub changes: Vec<PathChange>,
}

/// What a transaction is keyed by.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum TxKey {
    /// A ticket id from the subject.
    Ticket(String),
    /// A commit without one.
    Commit(String),
}

/// One grouped, filtered unit of change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transaction {
    /// Grouping key.
    pub key: TxKey,
    /// Units (for example crates) touched, each once.
    pub units: BTreeSet<String>,
    /// True when a commit of the transaction has a bug-fix subject (see `subject_kind`).
    pub fix: bool,
    /// True when a commit of the transaction has a Conventional Commits subject.
    pub conventional: bool,
}

/// How a commit subject reads under Conventional Commits 1.0.0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubjectKind {
    /// The subject is `type(scope)!: description`.
    pub conventional: bool,
    /// The type is `fix` and the scope is not in the ignored list.
    pub fix: bool,
}

/// Classify `subject`; a `fix` whose scope is in `ignored` is conventional but not a bug fix.
// frob:ticket 01MB9EGDJXPY5WDX75EJ1QPVQP
pub fn subject_kind(subject: &str, ignored: &[String]) -> SubjectKind {
    let none = SubjectKind {
        conventional: false,
        fix: false,
    };
    let Some((head, rest)) = subject.split_once(':') else {
        return none;
    };
    if !rest.starts_with(' ') || rest.trim().is_empty() {
        return none;
    }
    let head = head.strip_suffix('!').unwrap_or(head);
    let (ty, scope) = match head.split_once('(') {
        Some((t, s)) => match s.strip_suffix(')') {
            Some(s) => (t, Some(s)),
            None => return none,
        },
        None => (head, None),
    };
    if ty.is_empty() || !ty.chars().all(|c| c.is_ascii_alphabetic()) {
        return none;
    }
    let ignored_scope = scope.is_some_and(|s| ignored.iter().any(|i| i == s.trim()));
    SubjectKind {
        conventional: true,
        fix: ty.eq_ignore_ascii_case("fix") && !ignored_scope,
    }
}

/// The window, or why there is none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HistoryWindow {
    /// The last transactions reachable from `anchor`, newest first.
    Resolved {
        /// Where the walk started.
        anchor: Oid,
        /// The transactions.
        transactions: Vec<Transaction>,
    },
    /// Not enough history to judge; `reason` is stable text.
    Unresolved {
        /// Why (see [`REASON_SHALLOW`]).
        reason: &'static str,
    },
}

/// The `git log` format read by [`parse_log`]: a SOH-led header line, then `--name-status` lines.
pub const LOG_FORMAT: &str = "--format=%x01%H%x09%aE%x09%at%x09%P%x09%s";

/// Parse `git log -M --name-status` output made with [`LOG_FORMAT`].
pub fn parse_log(text: &str) -> Vec<RawCommit> {
    let mut out: Vec<RawCommit> = Vec::new();
    for line in text.lines() {
        if let Some(head) = line.strip_prefix('\u{1}') {
            let mut f = head.splitn(5, '\t');
            out.push(RawCommit {
                sha: f.next().unwrap_or_default().to_owned(),
                author: f.next().unwrap_or_default().to_owned(),
                author_time: f.next().and_then(|t| t.parse().ok()).unwrap_or_default(),
                parents: f
                    .next()
                    .unwrap_or_default()
                    .split_whitespace()
                    .map(str::to_owned)
                    .collect(),
                subject: f.next().unwrap_or_default().to_owned(),
                changes: Vec::new(),
            });
        } else if let Some(c) = out.last_mut() {
            let mut f = line.split('\t');
            let (Some(status), Some(first)) = (f.next(), f.next()) else {
                continue;
            };
            let change = match (status.chars().next(), f.next()) {
                (Some('R' | 'C'), Some(to)) => PathChange::Rename {
                    from: first.to_owned(),
                    to: to.to_owned(),
                },
                _ => PathChange::Touch(first.to_owned()),
            };
            c.changes.push(change);
        }
    }
    out
}

/// The ticket id in a subject: a parenthesised 26-character ULID, else a `~HANDLE` word.
pub fn ticket_of(subject: &str) -> Option<String> {
    const CROCKFORD: &str = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";
    for (i, _) in subject.match_indices('(') {
        let id = subject.get(i + 1..i + 27);
        if let Some(id) = id.filter(|id| id.chars().all(|c| CROCKFORD.contains(c)))
            && subject[i + 27..].starts_with(')')
        {
            return Some(id.to_owned());
        }
    }
    let at = subject.find('~')?;
    let handle: String = subject[at + 1..]
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
        .collect();
    (!handle.is_empty()).then(|| format!("~{handle}"))
}

/// Rewrite every path of `commits` (newest first) to the name it has at the newest commit, following renames.
pub fn follow_renames(commits: &mut [RawCommit]) {
    let mut current: BTreeMap<String, String> = BTreeMap::new();
    for commit in commits {
        for change in &mut commit.changes {
            match change {
                PathChange::Touch(p) => {
                    if let Some(now) = current.get(p.as_str()) {
                        p.clone_from(now);
                    }
                }
                PathChange::Rename { from, to } => {
                    let now = current.remove(to.as_str()).unwrap_or_else(|| to.clone());
                    current.insert(from.clone(), now.clone());
                    *change = PathChange::Touch(now);
                }
            }
        }
    }
}

/// What identifies a cherry-pick of `c`: the same author identity and author date, subject and changed paths.
///
/// A real cherry-pick keeps the author and the author date, so two commits that merely look alike (a run of `wip`
/// commits on the same files) differ in the date. Commits made in the same second still collide here; [`group`]
/// then tells them apart by ancestry ([`is_ancestor`]). Stands in for `git patch-id` (design Q3) without a diff
/// per commit; `None` when the commit changes nothing.
// frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
fn pick_signature(c: &RawCommit) -> Option<u64> {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut h = DefaultHasher::new();
    (!c.changes.is_empty()).then(|| {
        (&c.author, c.author_time, &c.subject, &c.changes).hash(&mut h);
        h.finish()
    })
}

/// Whether the commit at `from` reaches the commit at `to` through parents recorded in `commits`.
///
/// A cherry-pick lands on a different line of history, so a commit and its own ancestor are never the same pick.
// frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
fn is_ancestor(commits: &[RawCommit], at: &BTreeMap<&str, usize>, from: usize, to: usize) -> bool {
    let mut seen: BTreeSet<usize> = BTreeSet::new();
    let mut todo = vec![from];
    while let Some(i) = todo.pop() {
        if i == to {
            return true;
        }
        if seen.insert(i) {
            todo.extend(
                commits[i]
                    .parents
                    .iter()
                    .filter_map(|p| at.get(p.as_str()).copied()),
            );
        }
    }
    false
}

fn is_noise(path: &str, opts: &HistoryOpts) -> bool {
    DEFAULT_NOISE
        .iter()
        .copied()
        .chain(opts.exclude.iter().map(String::as_str))
        .any(|n| path.starts_with(n))
}

/// The grouped transactions of a commit list plus what an incremental update must know about it.
#[derive(Debug, Clone, Default)]
pub(crate) struct Grouped {
    /// The kept transactions, newest first, at most `window`.
    pub txs: Vec<Transaction>,
    /// For each kept transaction, the index of its oldest commit in the input.
    pub depths: Vec<usize>,
    /// The deepest commit index of any group (kept or dropped) at or before the last kept one.
    pub reach: usize,
    /// Every ticket id of a counted commit, kept or not.
    pub tickets: BTreeSet<String>,
    /// Every cherry-pick signature of a ticketless counted commit.
    pub picks: BTreeSet<u64>,
}

/// Group `commits` (newest first, renames already followed) into transactions and apply the filters.
///
/// A commit whose subject matches `skip_subjects` is dropped; noise paths are removed; commits sharing a ticket id
/// fold into one transaction and a ticketless cherry-pick (same author, author date, subject and paths, on unrelated lines of history) counts once; a transaction over `max_files` files or `max_units` units, or touching no unit, is
/// dropped; at most `window` transactions are kept. `unit_of` maps a current path to its unit.
// frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
pub fn transactions(
    commits: &[RawCommit],
    opts: &HistoryOpts,
    unit_of: &dyn Fn(&str) -> Option<String>,
) -> Vec<Transaction> {
    group(commits, opts, unit_of).txs
}

/// [`transactions`] with the bookkeeping the history cache keeps.
// frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
pub(crate) fn group(
    commits: &[RawCommit],
    opts: &HistoryOpts,
    unit_of: &dyn Fn(&str) -> Option<String>,
) -> Grouped {
    let mut order: Vec<TxKey> = Vec::new();
    let mut files: BTreeMap<TxKey, BTreeSet<&str>> = BTreeMap::new();
    let mut kinds: BTreeMap<TxKey, (bool, bool)> = BTreeMap::new();
    let mut depth: BTreeMap<TxKey, usize> = BTreeMap::new();
    let mut seen = Grouped::default();
    let mut picked: BTreeMap<u64, Vec<usize>> = BTreeMap::new();
    let mut at: Option<BTreeMap<&str, usize>> = None;
    for (idx, c) in commits.iter().enumerate() {
        if opts
            .skip_subjects
            .iter()
            .any(|s| c.subject.starts_with(s.as_str()))
        {
            continue;
        }
        let ticket = ticket_of(&c.subject);
        if let Some(t) = &ticket {
            seen.tickets.insert(t.clone());
        } else if let Some(sig) = pick_signature(c) {
            seen.picks.insert(sig);
            let same = picked.entry(sig).or_default();
            let at = at.get_or_insert_with(|| {
                commits
                    .iter()
                    .enumerate()
                    .map(|(i, c)| (c.sha.as_str(), i))
                    .collect()
            });
            let twin = same
                .iter()
                .any(|&j| !is_ancestor(commits, at, j, idx) && !is_ancestor(commits, at, idx, j));
            same.push(idx);
            if twin {
                continue;
            }
        }
        let key = ticket.map_or_else(|| TxKey::Commit(c.sha.clone()), TxKey::Ticket);
        let kind = subject_kind(&c.subject, &opts.fix_scopes_ignored);
        let state = kinds.entry(key.clone()).or_default();
        state.0 |= kind.fix;
        state.1 |= kind.conventional;
        depth.insert(key.clone(), idx);
        let paths = c.changes.iter().filter_map(|ch| match ch {
            PathChange::Touch(p) if !is_noise(p, opts) => Some(p.as_str()),
            _ => None,
        });
        if let Some(set) = files.get_mut(&key) {
            set.extend(paths);
        } else {
            order.push(key.clone());
            files.insert(key, paths.collect());
        }
    }
    let mut reach = 0;
    for key in order {
        let Some(paths) = files.remove(&key) else {
            continue;
        };
        reach = reach.max(depth.get(&key).copied().unwrap_or(0));
        let units: BTreeSet<String> = paths.iter().filter_map(|p| unit_of(p)).collect();
        let keep =
            !units.is_empty() && paths.len() <= opts.max_files && units.len() <= opts.max_units;
        if keep {
            let (fix, conventional) = kinds.get(&key).copied().unwrap_or_default();
            seen.depths.push(depth.get(&key).copied().unwrap_or(0));
            seen.txs.push(Transaction {
                key,
                units,
                fix,
                conventional,
            });
            if seen.txs.len() >= opts.window {
                break;
            }
        }
    }
    seen.reach = reach;
    seen
}

/// Apply the shallow rule: too few transactions on a shallow clone is unresolved.
pub fn resolve(
    shallow: bool,
    anchor: Oid,
    txs: Vec<Transaction>,
    opts: &HistoryOpts,
) -> HistoryWindow {
    if shallow && txs.len() < opts.window {
        HistoryWindow::Unresolved {
            reason: REASON_SHALLOW,
        }
    } else {
        HistoryWindow::Resolved {
            anchor,
            transactions: txs,
        }
    }
}

/// A store for the raw `git log` text of a history window, keyed by anchor commit and commit count.
///
/// The text is a pure function of both, so a hit skips the log walk (the dominant cost of a warm run).
#[derive(Clone, Copy)]
pub struct LogMemo<'a> {
    /// The stored text for a key, if any.
    pub load: &'a dyn Fn(&str) -> Option<String>,
    /// Remember `text` under a key.
    pub store: &'a dyn Fn(&str, &str),
}

impl Repo {
    /// The history window anchored at `merge-base(HEAD, base)` (at `HEAD` without `base`, or when unrelated).
    ///
    /// Reads at most `4 * window` commits before grouping, so the walk is bounded by the window, not the history.
    ///
    /// # Errors
    /// [`GitError`] when a revision does not resolve or git fails.
    // frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
    pub fn history_window(
        &self,
        cwd: &Path,
        base: Option<&str>,
        opts: &HistoryOpts,
        unit_of: &dyn Fn(&str) -> Option<String>,
    ) -> Result<HistoryWindow, GitError> {
        self.history_window_memo(cwd, base, opts, unit_of, None)
    }

    /// [`Repo::history_window`] that reads the raw log from `memo` when it holds it and stores it otherwise.
    ///
    /// # Errors
    /// [`GitError`] when a revision does not resolve or git fails.
    // frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
    pub fn history_window_memo(
        &self,
        cwd: &Path,
        base: Option<&str>,
        opts: &HistoryOpts,
        unit_of: &dyn Fn(&str) -> Option<String>,
        memo: Option<LogMemo<'_>>,
    ) -> Result<HistoryWindow, GitError> {
        let head = self.rev_parse("HEAD")?;
        let anchor = match base {
            Some(b) => self.merge_base("HEAD", b)?.unwrap_or(head),
            None => head,
        };
        let log = self.window_log(cwd, anchor, opts, memo)?;
        let mut commits = parse_log(&log);
        follow_renames(&mut commits);
        let txs = transactions(&commits, opts, unit_of);
        Ok(resolve(self.gix.is_shallow(), anchor, txs, opts))
    }

    /// The raw `git log` text of the window at `anchor`, from `memo` when it holds it.
    // frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
    fn window_log(
        &self,
        cwd: &Path,
        anchor: Oid,
        opts: &HistoryOpts,
        memo: Option<LogMemo<'_>>,
    ) -> Result<String, GitError> {
        let anchor_hex = anchor.to_string();
        let count = opts.window.saturating_mul(4);
        let memo_key = format!("{anchor_hex}-{count}");
        if let Some(text) = memo.and_then(|m| (m.load)(&memo_key)) {
            return Ok(text);
        }
        let text = self.log_text(cwd, &anchor_hex, count)?;
        if let Some(m) = memo {
            (m.store)(&memo_key, &text);
        }
        Ok(text)
    }

    /// The raw `git log` text of at most `count` non-merge commits of `spec` (a commit or a range).
    // frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
    pub(crate) fn log_text(
        &self,
        cwd: &Path,
        spec: &str,
        count: usize,
    ) -> Result<String, GitError> {
        let n = format!("-n{count}");
        let args = [
            "-c",
            "core.quotepath=off",
            "log",
            "--no-merges",
            "-M",
            "--name-status",
            "--use-mailmap",
            LOG_FORMAT,
            n.as_str(),
            spec,
        ];
        let out = self.git(cwd, &args, &GitOpts::default())?;
        if out.ok() {
            Ok(out.stdout)
        } else {
            Err(GitError::Rev {
                spec: spec.to_owned(),
                detail: out.text,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unit(p: &str) -> Option<String> {
        let rest = p.strip_prefix("crates/")?;
        rest.split_once('/').map(|(n, _)| n.to_owned())
    }

    fn commit(sha: &str, subject: &str, files: &[&str]) -> RawCommit {
        RawCommit {
            sha: sha.into(),
            author: "a@x".into(),
            subject: subject.into(),
            author_time: 0,
            parents: Vec::new(),
            changes: files
                .iter()
                .map(|f| PathChange::Touch((*f).into()))
                .collect(),
        }
    }

    const T1: &str = "01MB9EG6RZ4EX5PJ9XGXQ99DKM";

    // frob:tests crates/gob-git/src/history.rs::ticket_of
    #[test]
    fn a_ticket_id_or_handle_in_the_subject_is_found() {
        assert_eq!(ticket_of(&format!("feat(x): y ({T1})")), Some(T1.into()));
        assert_eq!(ticket_of("fix: z ~abc-1 done"), Some("~abc-1".into()));
        assert_eq!(ticket_of("fix: (not a ticket)"), None);
    }

    // frob:tests crates/gob-git/src/history.rs::transactions
    #[test]
    fn commits_of_one_ticket_count_once_and_plain_commits_each_count() {
        let s = format!("feat: a ({T1})");
        let cs = [
            commit("c3", &s, &["crates/a/x.rs"]),
            commit("c2", "plain", &["crates/b/y.rs"]),
            commit("c1", &s, &["crates/c/z.rs", "crates/a/x.rs"]),
        ];
        let got = transactions(&cs, &HistoryOpts::default(), &unit);
        assert_eq!(got.len(), 2, "{got:?}");
        assert_eq!(got[0].key, TxKey::Ticket(T1.into()));
        assert_eq!(got[0].units, ["a", "c"].map(String::from).into());
        assert_eq!(got[1].key, TxKey::Commit("c2".into()));
    }

    // frob:tests crates/gob-git/src/history.rs::transactions
    #[test]
    fn bulk_release_and_generated_noise_is_filtered() {
        let many: Vec<String> = (0..12).map(|i| format!("crates/n{i}/lib.rs")).collect();
        let many: Vec<&str> = many.iter().map(String::as_str).collect();
        let cs = [
            commit("bulk", "refactor: all", &many),
            commit("rel", "chore(release): 1.0", &["crates/a/x.rs"]),
            commit("ack", "ack: thing", &["crates/a/x.rs"]),
            commit("gen", "docs", &["docs/reference/a.md", "Cargo.lock"]),
            commit(
                "ok",
                "real",
                &["crates/a/x.rs", "changelog.d/q.md", "Cargo.lock"],
            ),
        ];
        let got = transactions(&cs, &HistoryOpts::default(), &unit);
        assert_eq!(got.len(), 1, "{got:?}");
        assert_eq!(got[0].key, TxKey::Commit("ok".into()));
        let few = HistoryOpts {
            max_files: 1,
            ..HistoryOpts::default()
        };
        assert!(
            transactions(&cs[4..], &few, &unit).len() == 1,
            "noise does not count toward max_files"
        );
    }

    // frob:tests crates/gob-git/src/history.rs::transactions
    #[test]
    fn the_window_keeps_only_the_newest_transactions() {
        let cs: Vec<RawCommit> = (0..5)
            .map(|i| commit(&format!("c{i}"), &format!("s{i}"), &["crates/a/x.rs"]))
            .collect();
        let opts = HistoryOpts {
            window: 2,
            ..HistoryOpts::default()
        };
        let got = transactions(&cs, &opts, &unit);
        assert_eq!(
            got.iter().map(|t| t.key.clone()).collect::<Vec<_>>(),
            [TxKey::Commit("c0".into()), TxKey::Commit("c1".into())]
        );
    }

    // frob:tests crates/gob-git/src/history.rs::parse_log
    // frob:tests crates/gob-git/src/history.rs::follow_renames
    #[test]
    fn an_old_path_is_followed_through_renames_to_its_current_name() {
        let log = "\u{1}n2\tm@x\t0\t\tmove back\nR100\tcrates/b/new.rs\tcrates/c/newer.rs\nM\tcrates/c/newer.rs\n\n\
\u{1}n1\tm@x\t0\t\tmove\nR090\tcrates/a/old.rs\tcrates/b/new.rs\n\n\
\u{1}n0\tm@x\t0\t\tedit old\nM\tcrates/a/old.rs\nD\tcrates/q/gone.rs\n";
        let mut cs = parse_log(log);
        assert_eq!(cs.len(), 3);
        follow_renames(&mut cs);
        assert_eq!(
            cs[2].changes[0],
            PathChange::Touch("crates/c/newer.rs".into())
        );
        assert_eq!(
            cs[2].changes[1],
            PathChange::Touch("crates/q/gone.rs".into())
        );
        assert_eq!(
            cs[1].changes[0],
            PathChange::Touch("crates/c/newer.rs".into())
        );
    }

    // frob:tests crates/gob-git/src/history.rs::resolve
    #[test]
    fn a_short_shallow_window_is_unresolved_and_a_full_one_is_not() {
        let anchor = Oid::null(gix::hash::Kind::Sha1);
        let opts = HistoryOpts {
            window: 2,
            ..HistoryOpts::default()
        };
        let tx = |k: &str| Transaction {
            key: TxKey::Commit(k.into()),
            units: BTreeSet::new(),
            fix: false,
            conventional: false,
        };
        assert_eq!(
            resolve(true, anchor, vec![tx("a")], &opts),
            HistoryWindow::Unresolved {
                reason: REASON_SHALLOW
            }
        );
        assert!(matches!(
            resolve(false, anchor, vec![tx("a")], &opts),
            HistoryWindow::Resolved { .. }
        ));
        assert!(matches!(
            resolve(true, anchor, vec![tx("a"), tx("b")], &opts),
            HistoryWindow::Resolved { .. }
        ));
    }

    fn git(repo: &Repo, dir: &Path, args: &[&str]) {
        let mut all = vec![
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.com",
            "-c",
            "commit.gpgsign=false",
        ];
        all.extend_from_slice(args);
        let out = repo.git(dir, &all, &GitOpts::default()).expect("spawn");
        assert!(out.ok(), "{args:?}: {}", out.text);
    }

    fn write_commit(repo: &Repo, dir: &Path, file: &str, msg: &str) {
        let p = dir.join(file);
        std::fs::create_dir_all(p.parent().expect("parent")).expect("mkdir");
        std::fs::write(&p, format!("{msg}\n")).expect("write");
        git(repo, dir, &["add", "-A"]);
        git(repo, dir, &["commit", "-q", "-m", msg]);
    }

    // frob:tests crates/gob-git/src/history.rs::history_window
    #[test]
    fn a_real_repo_window_follows_a_git_rename_and_anchors_at_the_merge_base() {
        let dir = tempfile::tempdir().expect("tempdir");
        let repo = Repo::init(dir.path()).expect("init");
        let d = dir.path();
        git(&repo, d, &["checkout", "-q", "-b", "main"]);
        write_commit(&repo, d, "crates/a/lib.rs", "one");
        std::fs::create_dir_all(d.join("crates/b")).expect("mkdir");
        git(&repo, d, &["mv", "crates/a/lib.rs", "crates/b/lib.rs"]);
        git(&repo, d, &["commit", "-q", "-m", "move"]);
        git(&repo, d, &["checkout", "-q", "-b", "topic"]);
        write_commit(&repo, d, "crates/z/new.rs", "under review");
        let opts = HistoryOpts::default();
        let got = repo
            .history_window(d, Some("main"), &opts, &unit)
            .expect("window");
        let HistoryWindow::Resolved { transactions, .. } = got else {
            panic!("{got:?}")
        };
        let keys: Vec<_> = transactions
            .iter()
            .map(|t| t.units.iter().cloned().collect::<Vec<_>>())
            .collect();
        assert_eq!(
            keys,
            vec![vec!["b".to_owned()], vec!["b".to_owned()]],
            "review change excluded, rename followed"
        );
    }

    // frob:tests crates/gob-git/src/history.rs::history_window_memo
    #[test]
    fn a_memoized_log_is_stored_once_and_replayed_without_git() {
        use std::cell::RefCell;
        use std::collections::HashMap;
        let dir = tempfile::tempdir().expect("tempdir");
        let repo = Repo::init(dir.path()).expect("init");
        write_commit(&repo, dir.path(), "crates/a/lib.rs", "one");
        let held: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
        let (load, store) = (
            |k: &str| held.borrow().get(k).cloned(),
            |k: &str, v: &str| {
                held.borrow_mut().insert(k.to_owned(), v.to_owned());
            },
        );
        let memo = LogMemo {
            load: &load,
            store: &store,
        };
        let opts = HistoryOpts::default();
        let first = repo
            .history_window_memo(dir.path(), None, &opts, &unit, Some(memo))
            .expect("window");
        assert_eq!(held.borrow().len(), 1);
        // A replay parses the stored text, not a fresh git log.
        let key = held.borrow().keys().next().cloned().expect("key");
        held.borrow_mut().insert(
            key,
            "\u{1}deadbeef\ta@x\t0\t\tfeat: edited\nM\tcrates/q/x.rs\n".to_owned(),
        );
        let again = repo
            .history_window_memo(dir.path(), None, &opts, &unit, Some(memo))
            .expect("window");
        assert_ne!(first, again, "the stored text is what is parsed");
    }

    // frob:tests crates/gob-git/src/history.rs::history_window
    #[test]
    fn a_shallow_clone_with_too_little_history_is_unresolved() {
        let src = tempfile::tempdir().expect("tempdir");
        let repo = Repo::init(src.path()).expect("init");
        for i in 0..3 {
            write_commit(
                &repo,
                src.path(),
                &format!("crates/a/f{i}.rs"),
                &format!("c{i}"),
            );
        }
        let dst = tempfile::tempdir().expect("tempdir");
        let url = format!("file://{}", gob_path::forward_slashes(src.path()));
        let to = dst.path().join("clone");
        git(
            &repo,
            dst.path(),
            &[
                "clone",
                "-q",
                "--depth",
                "1",
                &url,
                &gob_path::forward_slashes(&to),
            ],
        );
        let clone = Repo::discover(&to).expect("discover");
        let got = clone
            .history_window(&to, None, &HistoryOpts::default(), &unit)
            .expect("window");
        assert_eq!(
            got,
            HistoryWindow::Unresolved {
                reason: REASON_SHALLOW
            }
        );
    }

    // frob:ticket 01MB9EGDJXPY5WDX75EJ1QPVQP
    // frob:tests crates/gob-git/src/history.rs::subject_kind
    #[test]
    fn a_fix_subject_counts_unless_its_scope_is_ignored_or_it_is_not_conventional() {
        let ignored = HistoryOpts::default().fix_scopes_ignored;
        let kind = |s: &str| subject_kind(s, &ignored);
        assert!(kind("fix(land): stop the crash").fix);
        assert!(kind("fix: plain").fix);
        assert!(kind("fix(land)!: breaking").fix);
        assert!(!kind("fix(ci): pin the runner").fix);
        assert!(kind("fix(ci): pin the runner").conventional);
        assert!(!kind("feat(land): add").fix);
        assert_eq!(
            kind("Fix the thing"),
            SubjectKind {
                conventional: false,
                fix: false
            }
        );
        assert!(!kind("fix:nospace").conventional);
    }

    // frob:ticket 01MB9EGDJXPY5WDX75EJ1QPVQP
    // frob:tests crates/gob-git/src/history.rs::transactions
    #[test]
    fn a_transaction_is_a_fix_when_any_of_its_commits_is() {
        let commits = [
            commit(
                "a",
                "feat(x): add (01MB9EGDJXPY5WDX75EJ1QPVQP)",
                &["crates/x/a.rs"],
            ),
            commit(
                "b",
                "fix(x): repair (01MB9EGDJXPY5WDX75EJ1QPVQP)",
                &["crates/x/b.rs"],
            ),
            commit("c", "wip", &["crates/y/c.rs"]),
        ];
        let got = transactions(&commits, &HistoryOpts::default(), &unit);
        assert_eq!(got.len(), 2);
        assert!(got[0].fix && got[0].conventional);
        assert!(!got[1].fix && !got[1].conventional);
    }

    // frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
    // frob:tests crates/gob-git/src/history.rs::transactions
    #[test]
    fn a_ticketless_cherry_pick_counts_once_in_the_transactions() {
        let commits = [
            commit(
                "b2",
                "fix: same change",
                &["crates/x/a.rs", "crates/y/a.rs"],
            ),
            commit("m1", "feat: other", &["crates/x/a.rs"]),
            commit(
                "b1",
                "fix: same change",
                &["crates/x/a.rs", "crates/y/a.rs"],
            ),
        ];
        let got = transactions(&commits, &HistoryOpts::default(), &unit);
        let keys: Vec<_> = got.iter().map(|t| t.key.clone()).collect();
        assert_eq!(
            keys,
            vec![TxKey::Commit("b2".into()), TxKey::Commit("m1".into())]
        );
    }

    // frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
    // frob:tests crates/gob-git/src/history.rs::transactions
    #[test]
    fn same_subject_over_different_paths_is_not_a_cherry_pick() {
        let commits = [
            commit("a", "fix: tweak", &["crates/x/a.rs"]),
            commit("b", "fix: tweak", &["crates/y/a.rs"]),
        ];
        let got = transactions(&commits, &HistoryOpts::default(), &unit);
        assert_eq!(got.len(), 2);
    }

    // frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
    // frob:tests crates/gob-git/src/history.rs::transactions
    #[test]
    fn look_alike_commits_in_one_line_stay_distinct() {
        let mut commits = [
            commit("c3", "wip", &["crates/x/a.rs"]),
            commit("c2", "wip", &["crates/x/a.rs"]),
            commit("c1", "wip", &["crates/x/a.rs"]),
        ];
        commits[0].parents = vec!["c2".into()];
        commits[1].parents = vec!["c1".into()];
        let got = transactions(&commits, &HistoryOpts::default(), &unit);
        assert_eq!(got.len(), 3);
    }

    // frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
    // frob:tests crates/gob-git/src/history.rs::transactions
    #[test]
    fn the_same_author_date_on_unrelated_lines_is_one_cherry_pick() {
        let mut commits = [
            commit("p2", "wip", &["crates/x/a.rs"]),
            commit("p1", "wip", &["crates/x/a.rs"]),
            commit("root", "init", &["crates/x/b.rs"]),
        ];
        commits[0].parents = vec!["root".into()];
        commits[1].parents = vec!["root".into()];
        let got = transactions(&commits, &HistoryOpts::default(), &unit);
        assert_eq!(got.len(), 2);
        commits[1].author_time = 5;
        assert_eq!(
            transactions(&commits, &HistoryOpts::default(), &unit).len(),
            3
        );
    }
}
