//! The standing of tickets in the event-sourced frob ledger, read without frob.
//!
//! The ledger lives on the orphan branch `frob-tickets` (`[tickets] branch`): one directory
//! `.events/<ULID>/` per ticket holding `<EVENT-ULID>.toml` files. Products that may not depend on
//! frob (grimble judging `accept ... ticket=`) still need to know whether a ticket is open. This
//! crate answers only that, by git object access: it never checks anything out, never touches the
//! network and never writes.
//!
//! Fold rule, the one `frob-ledger` applies to the category: events sort by (ULID time, `at`, id);
//! the first is the single `create` carrying the starting `category`; each `transition` sets the
//! category to `to`; the ticket is closed exactly when the category is `done`, and the transition
//! into `done` carries the outcome. Every other event kind is ignored. A ticket whose events do not
//! parse, or break that shape, is [`Lookup::Unreadable`]: a ticket that cannot be read is never open.
//!
//! The ledger is read from the local branch and from its remote-tracking twin `origin/<branch>`
//! when each exists; a ticket closed in either is closed, so a stale copy can only close more.
// frob:ticket 01M9ZW44Z1QK3C31KZXG5MAJPA

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use gob_git::{Oid, Repo};

/// The directory of per-ticket event logs at the root of the ledger branch.
const EVENTS_DIR: &str = ".events";
/// Largest event file read; a bigger one makes its ticket unreadable.
const MAX_EVENT_BYTES: u64 = 1 << 20;
/// The categories a ticket can hold (`blocked` is derived, never stored).
const CATEGORIES: [&str; 4] = ["triage", "todo", "in-progress", "done"];
/// The outcomes a ticket can be closed with.
const OUTCOMES: [&str; 5] = ["fixed", "wont-fix", "duplicate", "invalid", "done"];
/// Crockford base32, the ULID alphabet.
const CROCKFORD: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// What the ledger says about one ticket.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Lookup {
    /// The ticket exists and is not done.
    Open,
    /// The ticket is done; carries its outcome.
    Closed(String),
    /// No readable ledger source holds the ticket.
    Missing,
    /// The ticket's events could not be read or folded; carries why.
    Unreadable(String),
}

/// Why no ledger could be read at all.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReadError {
    /// Neither `refs/heads/<branch>` nor `refs/remotes/origin/<branch>` resolves (or there is no repository).
    NoLedger(String),
}

impl std::fmt::Display for ReadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoLedger(why) => write!(f, "no ticket ledger branch: {why}"),
        }
    }
}

impl std::error::Error for ReadError {}

/// The standings of the tickets asked about, from every ledger source that resolved.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Standings {
    rows: BTreeMap<String, Lookup>,
}

impl Standings {
    /// The standing of the full ULID `id`; an id that was not asked about is [`Lookup::Missing`].
    #[must_use]
    pub fn lookup(&self, id: &str) -> Lookup {
        self.rows.get(id.trim()).cloned().unwrap_or(Lookup::Missing)
    }
}

/// The ref names read for ledger branch `branch`, local first.
fn sources(branch: &str) -> [String; 2] {
    [
        format!("refs/heads/{branch}"),
        format!("refs/remotes/origin/{branch}"),
    ]
}

/// The commit ids the ledger branch `branch` resolves to in the repository containing `root`, local first; empty when none.
///
/// A cheap fingerprint for cache keys: a ticket that closes moves a tip.
#[must_use]
pub fn tips(root: &Path, branch: &str) -> Vec<(String, String)> {
    let Ok(repo) = Repo::discover(root) else {
        return Vec::new();
    };
    sources(branch)
        .into_iter()
        .filter_map(|name| {
            let oid = repo.rev_parse(&name).ok()?;
            Some((name, oid.to_string()))
        })
        .collect()
}

/// Read the standing of each of `wanted` (full ULIDs) from the ledger branch `branch` of the repository containing `root`.
///
/// # Errors
///
/// [`ReadError::NoLedger`] when there is no repository or no source ref resolves: then nothing is known.
pub fn read(root: &Path, branch: &str, wanted: &BTreeSet<String>) -> Result<Standings, ReadError> {
    let repo = Repo::discover(root).map_err(|e| ReadError::NoLedger(e.to_string()))?;
    let tips = ledger_tips(&repo, branch)?;
    Ok(standings_at(&repo, &tips, wanted))
}

/// The merged standing of each of `wanted` across the ledger refs `tips`.
fn standings_at(repo: &Repo, tips: &[(String, Oid)], wanted: &BTreeSet<String>) -> Standings {
    let mut rows = BTreeMap::new();
    for id in wanted {
        let merged = tips
            .iter()
            .map(|(name, tip)| ticket_at(repo, name, tip, id))
            .fold(Lookup::Missing, merge);
        tracing::debug!(ticket = %id, standing = ?merged, "ticket standing read");
        rows.insert(id.clone(), merged);
    }
    Standings { rows }
}

/// The ledger refs that resolve for `branch`, with their tips.
fn ledger_tips(repo: &Repo, branch: &str) -> Result<Vec<(String, Oid)>, ReadError> {
    let tips: Vec<(String, Oid)> = sources(branch)
        .into_iter()
        .filter_map(|name| repo.rev_parse(&name).ok().map(|oid| (name, oid)))
        .collect();
    if tips.is_empty() {
        return Err(ReadError::NoLedger(format!(
            "neither refs/heads/{branch} nor refs/remotes/origin/{branch} exists"
        )));
    }
    Ok(tips)
}

/// Combine what two sources say: unreadable beats closed beats open beats missing.
fn merge(a: Lookup, b: Lookup) -> Lookup {
    fn rank(l: &Lookup) -> u8 {
        match l {
            Lookup::Unreadable(_) => 3,
            Lookup::Closed(_) => 2,
            Lookup::Open => 1,
            Lookup::Missing => 0,
        }
    }
    if rank(&b) > rank(&a) { b } else { a }
}

/// The standing of ticket `id` at commit `tip` (named `source` in messages).
fn ticket_at(repo: &Repo, source: &str, tip: &Oid, id: &str) -> Lookup {
    if !is_ulid(id) {
        return Lookup::Missing;
    }
    let listed = match repo.blobs_at(&format!("{tip}:{EVENTS_DIR}/{id}")) {
        Ok(listed) => listed,
        Err(gob_git::GitError::Rev { .. }) => return Lookup::Missing,
        Err(e) => return Lookup::Unreadable(format!("{source}: {e}")),
    };
    if listed.is_empty() {
        return Lookup::Missing;
    }
    let oids: Vec<Oid> = listed.iter().map(|(_, oid)| *oid).collect();
    let blobs = match repo.read_blobs_capped(&oids, MAX_EVENT_BYTES) {
        Ok(blobs) => blobs,
        Err(e) => return Lookup::Unreadable(format!("{source}: {e}")),
    };
    let mut events = Vec::with_capacity(listed.len());
    for ((path, _), bytes) in listed.iter().zip(blobs) {
        match parse_event(path, &bytes) {
            Ok(Some(event)) => events.push(event),
            Ok(None) => {}
            Err(why) => return Lookup::Unreadable(format!("{source}: {path}: {why}")),
        }
    }
    fold(events).unwrap_or_else(|why| Lookup::Unreadable(format!("{source}: {why}")))
}

/// The part of one event the standing depends on.
#[derive(Debug)]
struct Step {
    /// Fold order key: (ULID time in ms, `at` seconds, event id text).
    key: (u64, i64, String),
    what: What,
}

#[derive(Debug)]
enum What {
    Create { category: String },
    Transition { to: String, outcome: Option<String> },
}

/// Parse the event file `path` (`<EVENT-ULID>.toml`); `None` for a kind that does not move the category.
// frob:ticket 01MB6X5Q17BG9F6M2R8FCZ9KZD
fn parse_event(path: &str, bytes: &[u8]) -> Result<Option<Step>, String> {
    let stem = path
        .strip_suffix(".toml")
        .filter(|s| is_ulid(s))
        .ok_or("not a `<ULID>.toml` event file")?;
    let text = std::str::from_utf8(bytes).map_err(|_| "not valid UTF-8")?;
    let table: toml::Table = text.parse().map_err(|e: toml::de::Error| e.to_string())?;
    let kind = text_of(&table, "kind")?;
    if kind != "create" && kind != "transition" {
        return Ok(None);
    }
    let at: gob_time::Stamp = text_of(&table, "at")?.parse()?;
    let key = (
        ulid_millis(stem).ok_or("bad event id")?,
        at.unix(),
        stem.to_owned(),
    );
    let what = step_what(kind, &table)?;
    Ok(Some(Step { key, what }))
}

/// What a `create` or `transition` event does to the category, with its vocabulary checked.
// frob:ticket 01MB6X5Q17BG9F6M2R8FCZ9KZD
fn step_what(kind: &str, table: &toml::Table) -> Result<What, String> {
    if kind == "create" {
        let category = text_of(table, "category")?.to_owned();
        known(&CATEGORIES, &category, "category")?;
        return Ok(What::Create { category });
    }
    let to = text_of(table, "to")?.to_owned();
    known(&CATEGORIES, &to, "category")?;
    known(&CATEGORIES, text_of(table, "from")?, "category")?;
    let outcome = match table.get("outcome") {
        None => None,
        Some(v) => {
            let o = v.as_str().ok_or("`outcome` is not text")?.to_owned();
            known(&OUTCOMES, &o, "outcome")?;
            Some(o)
        }
    };
    Ok(What::Transition { to, outcome })
}

fn text_of<'t>(table: &'t toml::Table, key: &str) -> Result<&'t str, String> {
    table
        .get(key)
        .and_then(toml::Value::as_str)
        .ok_or_else(|| format!("missing or non-text `{key}`"))
}

fn known(set: &[&str], value: &str, what: &str) -> Result<(), String> {
    if set.contains(&value) {
        Ok(())
    } else {
        Err(format!("unknown {what} `{value}`"))
    }
}

/// Fold the steps of one ticket into its standing.
fn fold(mut steps: Vec<Step>) -> Result<Lookup, String> {
    steps.sort_by(|a, b| a.key.cmp(&b.key));
    let mut iter = steps.into_iter();
    let Some(Step {
        what: What::Create { category },
        ..
    }) = iter.next()
    else {
        return Err("the first event is not `create`".to_owned());
    };
    let mut category = category;
    let mut outcome: Option<String> = None;
    for step in iter {
        match step.what {
            What::Create { .. } => return Err("a second `create` event".to_owned()),
            What::Transition { to, outcome: o } => {
                match (to == "done", &o) {
                    (true, None) => return Err("a transition to done has no outcome".to_owned()),
                    (false, Some(_)) => {
                        return Err("an outcome on a transition that is not to done".to_owned());
                    }
                    _ => {}
                }
                category = to;
                outcome = o;
            }
        }
    }
    if category == "done" {
        Ok(Lookup::Closed(outcome.unwrap_or_else(|| "done".to_owned())))
    } else {
        Ok(Lookup::Open)
    }
}

/// Whether `s` is a canonical (upper-case) 26-character ULID.
fn is_ulid(s: &str) -> bool {
    s.len() == 26 && ulid_millis(s).is_some() && s.bytes().all(|b| CROCKFORD.contains(&b))
}

/// The 48-bit millisecond timestamp of the ULID `s`: its first ten characters.
fn ulid_millis(s: &str) -> Option<u64> {
    let head = s.get(..10)?;
    let mut millis: u64 = 0;
    for (i, b) in head.bytes().enumerate() {
        let digit = CROCKFORD.iter().position(|c| *c == b)? as u64;
        // The first character holds only 3 bits: anything above 7 overflows 48 bits.
        if i == 0 && digit > 7 {
            return None;
        }
        millis = (millis << 5) | digit;
    }
    Some(millis)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gob_git::{CommitOptions, RelPath};

    const T1: &str = "01M9ZS7Y3X3FTAXK25GNHG4F3T";
    const T2: &str = "01M9ZW44Z1QK3C31KZXG5MAJPA";
    const T3: &str = "01M9ZW44Z1QK3C31KZXG5MAJPB";

    fn create(category: &str) -> String {
        format!(
            "kind = \"create\"\ntitle = \"t\"\ntype = \"task\"\ncategory = \"{category}\"\nat = \"2026-12-16T15:58:53Z\"\nactor = \"a\"\nrev = 1\n"
        )
    }

    fn transition(from: &str, to: &str, outcome: Option<&str>) -> String {
        let o = outcome.map_or(String::new(), |o| format!("outcome = \"{o}\"\n"));
        format!(
            "kind = \"transition\"\nfrom = \"{from}\"\nto = \"{to}\"\n{o}at = \"2026-12-17T10:00:00Z\"\nactor = \"a\"\nrev = 1\n"
        )
    }

    /// A repository with ledger branch `branch` holding `(ticket, event file, text)` rows.
    fn fixture(branch_ref: &str, rows: &[(&str, &str, String)]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().expect("tempdir");
        let repo = Repo::init(dir.path()).expect("init");
        let cfg = std::fs::read_to_string(repo.git_dir().join("config")).expect("config");
        std::fs::write(
            repo.git_dir().join("config"),
            format!("{cfg}[user]\n\tname = T\n\temail = t@example.com\n"),
        )
        .expect("identity");
        drop(repo);
        let repo = Repo::discover(dir.path()).expect("discover");
        commit(&repo, branch_ref, rows);
        dir
    }

    fn commit(repo: &Repo, branch_ref: &str, rows: &[(&str, &str, String)]) {
        let changes: Vec<(RelPath, Option<Vec<u8>>)> = rows
            .iter()
            .map(|(t, f, text)| {
                (
                    RelPath::new(format!(".events/{t}/{f}")).expect("path"),
                    Some(text.clone().into_bytes()),
                )
            })
            .collect();
        repo.commit_paths(branch_ref, &changes, "events", &CommitOptions::default())
            .expect("commit");
    }

    type Row<'a> = (&'a str, &'a str, String);

    fn ids(list: &[&str]) -> BTreeSet<String> {
        list.iter().map(|s| (*s).to_owned()).collect()
    }

    const E1: &str = "01M9ZS7Y3X3FTAXK25GNHG4F3V.toml";
    const E2: &str = "01M9ZT0000000000000000000A.toml";
    const E3: &str = "01M9ZT0000000000000000000B.toml";

    // frob:ticket 01M9ZW44Z1QK3C31KZXG5MAJPA
    #[test]
    fn an_open_done_and_reopened_ticket_fold_to_their_standing() {
        let dir = fixture(
            "refs/heads/frob-tickets",
            &[
                (T1, E1, create("todo")),
                (T2, E1, create("todo")),
                (T2, E2, transition("todo", "done", Some("fixed"))),
                (T3, E1, create("todo")),
                (T3, E2, transition("todo", "done", Some("wont-fix"))),
                (T3, E3, transition("done", "todo", None)),
            ],
        );
        let s = read(
            dir.path(),
            "frob-tickets",
            &ids(&[T1, T2, T3, "01M9ZZZZZZZZZZZZZZZZZZZZZZ"]),
        )
        .expect("read");
        assert_eq!(s.lookup(T1), Lookup::Open);
        assert_eq!(s.lookup(T2), Lookup::Closed("fixed".to_owned()));
        assert_eq!(s.lookup(T3), Lookup::Open);
        assert_eq!(s.lookup("01M9ZZZZZZZZZZZZZZZZZZZZZZ"), Lookup::Missing);
    }

    // frob:ticket 01M9ZW44Z1QK3C31KZXG5MAJPA
    #[test]
    fn an_absent_ledger_ref_is_an_error() {
        let dir = fixture("refs/heads/other", &[(T1, E1, create("todo"))]);
        assert!(read(dir.path(), "frob-tickets", &ids(&[T1])).is_err());
        let plain = tempfile::tempdir().expect("tempdir");
        assert!(read(plain.path(), "frob-tickets", &ids(&[T1])).is_err());
    }

    // frob:ticket 01M9ZW44Z1QK3C31KZXG5MAJPA
    #[test]
    fn a_remote_tracking_close_wins_over_a_stale_local_open() {
        let dir = fixture("refs/heads/frob-tickets", &[(T1, E1, create("todo"))]);
        let repo = Repo::discover(dir.path()).expect("discover");
        commit(
            &repo,
            "refs/remotes/origin/frob-tickets",
            &[
                (T1, E1, create("todo")),
                (T1, E2, transition("todo", "done", Some("fixed"))),
            ],
        );
        let s = read(dir.path(), "frob-tickets", &ids(&[T1])).expect("read");
        assert_eq!(s.lookup(T1), Lookup::Closed("fixed".to_owned()));
    }

    // frob:ticket 01M9ZW44Z1QK3C31KZXG5MAJPA
    #[test]
    fn a_ticket_that_cannot_be_folded_is_unreadable_never_open() {
        let bad: [(&str, Vec<Row>); 4] = [
            ("garbage", vec![(T1, E1, "not = [toml".to_owned())]),
            (
                "no create",
                vec![(T1, E2, transition("todo", "done", Some("fixed")))],
            ),
            ("unknown category", vec![(T1, E1, create("blocked"))]),
            (
                "done without outcome",
                vec![
                    (T1, E1, create("todo")),
                    (T1, E2, transition("todo", "done", None)),
                ],
            ),
        ];
        for (why, rows) in bad {
            let dir = fixture("refs/heads/frob-tickets", &rows);
            let s = read(dir.path(), "frob-tickets", &ids(&[T1])).expect("read");
            assert!(
                matches!(s.lookup(T1), Lookup::Unreadable(_)),
                "{why}: {:?}",
                s.lookup(T1)
            );
        }
    }

    // frob:ticket 01M9ZW44Z1QK3C31KZXG5MAJPA
    #[test]
    fn events_fold_in_ulid_time_order_whatever_their_path_order() {
        // The close carries the later ULID, so the ticket ends closed; the reopen's id sorts first.
        let dir = fixture(
            "refs/heads/frob-tickets",
            &[
                (T1, E1, create("todo")),
                (
                    T1,
                    "01M9ZT0000000000000000000A.toml",
                    transition("done", "todo", None),
                ),
                (
                    T1,
                    "01M9ZT0000000000000000000B.toml",
                    transition("todo", "done", Some("fixed")),
                ),
            ],
        );
        let s = read(dir.path(), "frob-tickets", &ids(&[T1])).expect("read");
        assert_eq!(s.lookup(T1), Lookup::Closed("fixed".to_owned()));
    }

    // frob:ticket 01M9ZW44Z1QK3C31KZXG5MAJPA
    #[test]
    fn ulid_checks_are_strict() {
        assert!(is_ulid(T1));
        assert!(!is_ulid("01m9zs7y3x3ftaxk25ghg4f3t"));
        assert!(!is_ulid("81M9ZS7Y3X3FTAXK25GNHG4F3T"));
        assert!(!is_ulid("short"));
        assert_eq!(ulid_millis("0000000001"), Some(1));
    }

    // frob:ticket 01M9ZZQXEV20H6T10AA9TEHWKR
    // frob:tests crates/gob-ticket-standing/src/lib.rs::tips
    #[test]
    fn tips_name_the_resolving_ledger_refs_and_are_empty_without_one() {
        let dir = fixture("refs/heads/frob-tickets", &[(T1, E1, create("todo"))]);
        let t = tips(dir.path(), "frob-tickets");
        assert_eq!(t.len(), 1, "{t:?}");
        assert!(t[0].0.contains("frob-tickets"));
        let plain = tempfile::tempdir().expect("tempdir");
        assert!(tips(plain.path(), "frob-tickets").is_empty());
        assert!(tips(dir.path(), "no-such-branch").is_empty());
    }
}
