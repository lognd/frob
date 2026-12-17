//! The ticket standings an `accept ... ticket=` is judged against (debt-forms.md 4.2, 4.5).
//!
//! A ticket-bounded accept is live only while its ticket is open. The standings come from, in order:
//! the ledger directory checked out under the repository root (`[tickets] dir`, one `.md` file per
//! ticket with a `+++` TOML front matter), else the real event-sourced ledger on the orphan branch
//! (`[tickets] branch`, default `frob-tickets`) read by git object access with no checkout and no
//! network (`gob-ticket-standing`). With neither, the ledger is unavailable and every ticket is
//! unknown: an accept that rests on a ticket then fails closed, as does a ticket that cannot be read.
// frob:ticket 01M9ZS7Y3X3FTAXK25GNHG4F3T
// frob:ticket 01M9ZW44Z1QK3C31KZXG5MAJPA

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// What the ledger says about one ticket reference.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Standing {
    /// The ticket exists, is not done and carries no outcome.
    Open,
    /// The ticket is done or dropped; carries the outcome (or `done`).
    Closed(String),
    /// The ledger is readable and holds no such ticket.
    Missing,
    /// There is no readable ledger: the question cannot be decided.
    Unavailable,
}

impl From<gob_ticket_standing::Lookup> for Standing {
    /// A ticket whose events cannot be read is unavailable: never open.
    fn from(l: gob_ticket_standing::Lookup) -> Self {
        use gob_ticket_standing::Lookup;
        match l {
            Lookup::Open => Self::Open,
            Lookup::Closed(o) => Self::Closed(o),
            Lookup::Missing => Self::Missing,
            Lookup::Unreadable(_) => Self::Unavailable,
        }
    }
}

impl Standing {
    /// True only for an open ticket; every other standing fails closed.
    #[must_use]
    pub fn is_open(&self) -> bool {
        matches!(self, Self::Open)
    }
}

/// The ticket standings of one run; empty and unavailable by default.
#[derive(Clone, Debug, Default)]
pub struct Tickets {
    known: Option<BTreeMap<String, Standing>>,
}

impl Tickets {
    /// A ledger that cannot be read: every ticket is [`Standing::Unavailable`].
    #[must_use]
    pub fn unavailable() -> Self {
        Self::default()
    }

    /// A readable ledger holding exactly `rows` (id, standing).
    #[must_use]
    pub fn from_rows(rows: impl IntoIterator<Item = (String, Standing)>) -> Self {
        Self {
            known: Some(rows.into_iter().collect()),
        }
    }

    /// The standings of `wanted` (full ULIDs): from the ticket files under `<root>/<ledger_dir>` when it holds any,
    /// else from the event-sourced ledger branch of the repository; unavailable when neither can be read.
    // frob:ticket 01M9ZW44Z1QK3C31KZXG5MAJPA
    #[must_use]
    pub fn read(root: &Path, ledger_dir: &str, wanted: &BTreeSet<String>) -> Self {
        let dir = root.join(ledger_dir.trim_matches('/'));
        let mut rows = BTreeMap::new();
        walk(&dir, &mut rows);
        if !rows.is_empty() {
            tracing::debug!(
                tickets = rows.len(),
                "ticket ledger read from the directory"
            );
            return Self { known: Some(rows) };
        }
        // Trunk mode keeps tickets on the trunk under the ledger directory: no ledger branch is read, so it fails closed.
        if gob_config::ledger_is_trunk(root) {
            tracing::debug!(
                "ref_mode trunk and no ledger directory; ticket-bounded accepts fail closed"
            );
            return Self::unavailable();
        }
        let branch = gob_config::ledger_branch(root);
        match gob_ticket_standing::read(root, &branch, wanted) {
            Ok(found) => {
                let rows = wanted
                    .iter()
                    .map(|id| (id.clone(), Standing::from(found.lookup(id))))
                    .collect();
                tracing::debug!(%branch, tickets = wanted.len(), "ticket ledger read from the branch");
                Self { known: Some(rows) }
            }
            Err(why) => {
                tracing::debug!(dir = %gob_path::Shown::of(&dir), %why, "no ticket ledger; ticket-bounded accepts fail closed");
                Self::unavailable()
            }
        }
    }

    /// A cheap fingerprint of the ticket files (names, sizes, modified times) under `<root>/<ledger_dir>`,
    /// for cache keys: a ticket that closes changes it. Empty when there is no ledger directory.
    #[must_use]
    pub fn fingerprint(root: &Path, ledger_dir: &str) -> String {
        let dir = root.join(ledger_dir.trim_matches('/'));
        let mut rows = Vec::new();
        for file in ledger_files(&dir) {
            let path = dir.join(&file.path);
            let Ok(meta) = std::fs::metadata(&path) else {
                continue;
            };
            let stamp = meta
                .modified()
                .ok()
                .and_then(|m| m.duration_since(std::time::UNIX_EPOCH).ok())
                .map_or(0, |d| d.as_nanos());
            rows.push(format!(
                "{}:{}:{stamp}",
                gob_path::Shown::of(&path),
                file.size
            ));
        }
        rows.sort();
        // frob:ticket 01M9ZW44Z1QK3C31KZXG5MAJPA
        // The ledger branch tips: closing a ticket on the branch moves one.
        for (name, tip) in gob_ticket_standing::tips(root, &gob_config::ledger_branch(root)) {
            rows.push(format!("{name}={tip}"));
        }
        rows.join("|")
    }

    /// The standing of the full ULID `id`.
    #[must_use]
    pub fn standing(&self, id: &str) -> Standing {
        match &self.known {
            None => Standing::Unavailable,
            Some(m) => m.get(id.trim()).cloned().unwrap_or(Standing::Missing),
        }
    }
}

/// Why an `accept` with these exits is no longer live on `today`; `None` while every written exit holds.
///
/// `standing` is what the ledger says about `ticket` (`None` reads as unavailable). With both exits
/// the earlier wins: either one failing ends the accept. With neither, there is no exit and the
/// accept is a permanent acceptance, which fails.
// frob:ticket 01M9ZS7Y3X3FTAXK25GNHG4F3T
#[must_use]
pub fn exit_problem(
    until: Option<&str>,
    ticket: Option<&str>,
    standing: Option<&Standing>,
    today: gob_time::Day,
) -> Option<String> {
    if until.is_none() && ticket.is_none() {
        return Some(
            "has neither `until=` nor `ticket=`; an `accept` needs an exit, or write `exempt`"
                .to_owned(),
        );
    }
    if let Some(u) = until {
        match u.parse::<gob_time::Day>() {
            Ok(d) if today <= d => {}
            Ok(_) => {
                return Some(format!(
                    "expired on {u}; renew it in a reviewed change or remove it"
                ));
            }
            Err(_) => {
                return Some(format!(
                    "has an unreadable `until={u}`; write `until=YYYY-MM-DD`"
                ));
            }
        }
    }
    let t = ticket?;
    match standing.unwrap_or(&Standing::Unavailable) {
        Standing::Open => None,
        Standing::Closed(o) => Some(format!(
            "rests on ticket `{t}`, which is closed ({o}) while the accept still stands: the debt was claimed resolved but is still present; fix the code and remove the accept, or reopen the work under a new ticket"
        )),
        Standing::Missing => Some(format!(
            "rests on ticket `{t}`, which the ledger does not hold; name an open ticket"
        )),
        Standing::Unavailable => Some(format!(
            "rests on ticket `{t}`, but no ticket ledger could be read, so it is not trusted (fails closed)"
        )),
    }
}

// frob:ticket 01MA04T1EKZ1N58F6DP7JRCCD9
/// The visible files at most five levels under `dir`, listed through `gob-walk`; empty when `dir` is unreadable.
fn ledger_files(dir: &Path) -> Vec<gob_walk::PathEntry> {
    let Ok(found) = gob_walk::walk_paths(dir, &gob_walk::WalkConfig::source_scan(&[])) else {
        return Vec::new();
    };
    found
        .files
        .into_iter()
        .filter(|f| {
            let parts: Vec<&str> = f.path.split('/').collect();
            parts.len() <= 5 && parts.iter().all(|c| !c.starts_with('.'))
        })
        .collect()
}

/// The markdown files of the ledger tree under `dir`.
fn ledger_markdown(dir: &Path) -> Vec<PathBuf> {
    ledger_files(dir)
        .iter()
        .map(|file| dir.join(&file.path))
        .filter(|path| path.extension().is_some_and(|e| e == "md"))
        .collect()
}

/// The row of one ticket file; none when it cannot be read or has no readable front matter.
fn read_row(path: &Path) -> Option<(String, Standing)> {
    let text = std::fs::read_to_string(path).ok()?;
    parse_front_matter(&text)
}

fn walk(dir: &Path, rows: &mut BTreeMap<String, Standing>) {
    rows.extend(ledger_markdown(dir).iter().filter_map(|p| read_row(p)));
}

/// The `id` and standing of a ticket file's `+++` front matter.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn parse_front_matter(text: &str) -> Option<(String, Standing)> {
    let body = text.strip_prefix("+++")?;
    let (head, _) = body.split_once("\n+++")?;
    let t: toml::Table = head.parse().ok()?;
    let id = front_str(&t, "id")?.to_owned();
    Some((id, front_standing(&t)?))
}

/// The standing the front matter's `category` and `outcome` give; `None` with neither.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn front_standing(t: &toml::Table) -> Option<Standing> {
    match (front_str(t, "category"), front_str(t, "outcome")) {
        (Some("done"), o) => Some(Standing::Closed(o.unwrap_or("done").to_owned())),
        (_, Some(o)) => Some(Standing::Closed(o.to_owned())),
        (Some(_), None) => Some(Standing::Open),
        // No category: the standing is unreadable, never open.
        (None, None) => None,
    }
}

/// The string value of front-matter key `k`.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn front_str<'t>(t: &'t toml::Table, k: &str) -> Option<&'t str> {
    t.get(k).and_then(toml::Value::as_str)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_todo_ticket_is_open_and_a_done_or_dropped_one_is_closed() {
        let mk =
            |cat: &str, out: &str| format!("+++\nid = \"X\"\ncategory = \"{cat}\"\n{out}+++\nbody");
        assert_eq!(
            parse_front_matter(&mk("todo", "")).map(|r| r.1),
            Some(Standing::Open)
        );
        assert_eq!(
            parse_front_matter(&mk("done", "outcome = \"wont-fix\"\n")).map(|r| r.1),
            Some(Standing::Closed("wont-fix".into()))
        );
        assert!(parse_front_matter("no front matter").is_none());
    }

    const OPEN: &str = "01M9ZW44Z1QK3C31KZXG5MAJPA";
    const DONE: &str = "01M9ZS7Y3X3FTAXK25GNHG4F3T";
    const GONE: &str = "01M9ZW44Z1QK3C31KZXG5MAJPB";

    /// A repository whose `frob-tickets` branch holds `OPEN` (todo) and `DONE` (closed fixed), event-sourced, nothing checked out.
    fn event_sourced(branch_ref: &str) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let repo = gob_git::Repo::init(dir.path()).unwrap();
        let cfg = std::fs::read_to_string(repo.git_dir().join("config")).unwrap();
        std::fs::write(
            repo.git_dir().join("config"),
            format!("{cfg}[user]\n\tname = T\n\temail = t@example.com\n"),
        )
        .unwrap();
        drop(repo);
        let repo = gob_git::Repo::discover(dir.path()).unwrap();
        let create = "kind = \"create\"\ntitle = \"t\"\ntype = \"task\"\ncategory = \"todo\"\nat = \"2026-12-16T15:58:53Z\"\nactor = \"a\"\nrev = 1\n";
        let close = "kind = \"transition\"\nfrom = \"todo\"\nto = \"done\"\noutcome = \"fixed\"\nat = \"2026-12-17T10:00:00Z\"\nactor = \"a\"\nrev = 1\n";
        let file = |t: &str, e: &str, text: &str| {
            (
                gob_git::RelPath::new(format!(".events/{t}/{e}.toml")).unwrap(),
                Some(text.as_bytes().to_vec()),
            )
        };
        repo.commit_paths(
            branch_ref,
            &[
                file(OPEN, "01M9ZW44Z3GK9WGHQKDEPA1Y5F", create),
                file(DONE, "01M9ZS7Y3X3FTAXK25GNHG4F3V", create),
                file(DONE, "01M9ZT0000000000000000000A", close),
            ],
            "events",
            &gob_git::CommitOptions::default(),
        )
        .unwrap();
        dir
    }

    fn judged(t: &Tickets, id: &str) -> Option<String> {
        exit_problem(
            None,
            Some(id),
            Some(&t.standing(id)),
            "2026-12-18".parse().unwrap(),
        )
    }

    // frob:ticket 01M9ZW44Z1QK3C31KZXG5MAJPA
    #[test]
    fn the_event_sourced_ledger_branch_decides_open_closed_and_missing() {
        let dir = event_sourced("refs/heads/frob-tickets");
        let wanted = [OPEN, DONE, GONE].map(str::to_owned).into_iter().collect();
        let t = Tickets::read(dir.path(), "tickets", &wanted);
        assert_eq!(t.standing(OPEN), Standing::Open);
        assert_eq!(
            judged(&t, OPEN),
            None,
            "an open ticket keeps its accept live"
        );
        assert_eq!(t.standing(DONE), Standing::Closed("fixed".into()));
        assert!(judged(&t, DONE).unwrap().contains("closed"));
        assert_eq!(t.standing(GONE), Standing::Missing);
        assert!(judged(&t, GONE).unwrap().contains("does not hold"));
    }

    // frob:ticket 01M9ZW44Z1QK3C31KZXG5MAJPA
    #[test]
    fn an_absent_ledger_ref_fails_closed() {
        let dir = event_sourced("refs/heads/unrelated");
        let wanted = [OPEN].map(str::to_owned).into_iter().collect();
        let t = Tickets::read(dir.path(), "tickets", &wanted);
        assert_eq!(t.standing(OPEN), Standing::Unavailable);
        assert!(judged(&t, OPEN).unwrap().contains("fails closed"));
    }

    // frob:ticket 01M9ZW44Z1QK3C31KZXG5MAJPA
    #[test]
    fn trunk_mode_never_reads_the_ledger_branch() {
        let dir = event_sourced("refs/heads/frob-tickets");
        std::fs::write(
            dir.path().join("frob.toml"),
            "[tickets]\nref_mode = \"trunk\"\n",
        )
        .unwrap();
        let wanted = [OPEN].map(str::to_owned).into_iter().collect();
        assert_eq!(
            Tickets::read(dir.path(), "tickets", &wanted).standing(OPEN),
            Standing::Unavailable
        );
    }

    // frob:ticket 01M9ZW44Z1QK3C31KZXG5MAJPA
    #[test]
    fn the_configured_branch_name_is_read_from_frob_toml() {
        let dir = event_sourced("refs/heads/tix");
        let wanted: BTreeSet<String> = [OPEN].map(str::to_owned).into_iter().collect();
        assert_eq!(
            Tickets::read(dir.path(), "tickets", &wanted).standing(OPEN),
            Standing::Unavailable
        );
        std::fs::write(
            dir.path().join("frob.toml"),
            "[tickets]\nbranch = \"tix\"\n",
        )
        .unwrap();
        assert_eq!(
            Tickets::read(dir.path(), "tickets", &wanted).standing(OPEN),
            Standing::Open
        );
    }

    // frob:ticket 01M9ZZQXEV20H6T10AA9TEHWKR
    // frob:tests crates/grimble-bind/src/tickets.rs::Standing.is_open
    // frob:tests crates/grimble-bind/src/tickets.rs::Tickets.from_rows
    #[test]
    fn rows_decide_standing_and_only_open_is_open() {
        let t = Tickets::from_rows([
            (OPEN.to_owned(), Standing::Open),
            (DONE.to_owned(), Standing::Closed("done".into())),
        ]);
        assert!(t.standing(OPEN).is_open());
        assert!(!t.standing(DONE).is_open());
        assert!(!t.standing(GONE).is_open());
        assert!(!Standing::Unavailable.is_open());
    }

    // frob:ticket 01M9ZZQXEV20H6T10AA9TEHWKR
    // frob:tests crates/grimble-bind/src/tickets.rs::Tickets.fingerprint
    #[test]
    fn the_fingerprint_is_empty_without_a_ledger_directory_and_changes_with_a_ticket() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(Tickets::fingerprint(dir.path(), "tickets"), "");
        std::fs::create_dir(dir.path().join("tickets")).unwrap();
        std::fs::write(dir.path().join("tickets").join("a.toml"), "x = 1\n").unwrap();
        let one = Tickets::fingerprint(dir.path(), "tickets");
        std::fs::write(dir.path().join("tickets").join("b.toml"), "x = 22\n").unwrap();
        assert!(!one.is_empty());
        assert_ne!(one, Tickets::fingerprint(dir.path(), "tickets"));
    }
}
