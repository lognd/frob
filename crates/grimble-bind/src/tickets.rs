//! The ticket standings an `accept ... ticket=` is judged against (debt-forms.md 4.2, 4.5).
//!
//! A ticket-bounded accept is live only while its ticket is open. The standings come from the
//! ledger directory checked out under the repository root (`[tickets] dir`, one `.md` file per
//! ticket with a `+++` TOML front matter). With no such directory the ledger is unavailable and
//! every ticket is unknown: an accept that rests on a ticket then fails closed.
// frob:ticket 01M9ZS7Y3X3FTAXK25GNHG4F3T

use std::collections::BTreeMap;
use std::path::Path;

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

    /// Read the ticket files under `<root>/<ledger_dir>`; unavailable when the directory is absent or holds no ticket.
    #[must_use]
    pub fn read(root: &Path, ledger_dir: &str) -> Self {
        let dir = root.join(ledger_dir.trim_matches('/'));
        let mut rows = BTreeMap::new();
        walk(&dir, &mut rows, 0);
        if rows.is_empty() {
            tracing::debug!(dir = %gob_path::Shown::of(&dir), "no ticket ledger on disk; ticket-bounded accepts fail closed");
            return Self::unavailable();
        }
        tracing::debug!(tickets = rows.len(), "ticket ledger read");
        Self { known: Some(rows) }
    }

    /// A cheap fingerprint of the ticket files (names, sizes, modified times) under `<root>/<ledger_dir>`,
    /// for cache keys: a ticket that closes changes it. Empty when there is no ledger directory.
    #[must_use]
    pub fn fingerprint(root: &Path, ledger_dir: &str) -> String {
        fn go(dir: &Path, depth: usize, out: &mut Vec<String>) {
            let Ok(read) = std::fs::read_dir(dir) else {
                return;
            };
            for entry in read.flatten() {
                if entry.file_name().as_encoded_bytes().first() == Some(&b'.') {
                    continue;
                }
                let Ok(meta) = entry.metadata() else {
                    continue;
                };
                if meta.is_dir() && depth < 4 {
                    go(&entry.path(), depth + 1, out);
                } else if meta.is_file() {
                    let stamp = meta
                        .modified()
                        .ok()
                        .and_then(|m| m.duration_since(std::time::UNIX_EPOCH).ok())
                        .map_or(0, |d| d.as_nanos());
                    out.push(format!(
                        "{}:{}:{stamp}",
                        gob_path::Shown::of(&entry.path()),
                        meta.len()
                    ));
                }
            }
        }
        let mut rows = Vec::new();
        go(&root.join(ledger_dir.trim_matches('/')), 0, &mut rows);
        rows.sort();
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

fn walk(dir: &Path, rows: &mut BTreeMap<String, Standing>, depth: usize) {
    let Ok(read) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in read.flatten() {
        let path = entry.path();
        if entry.file_name().as_encoded_bytes().first() == Some(&b'.') {
            continue;
        }
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() && depth < 4 {
            walk(&path, rows, depth + 1);
        } else if kind.is_file()
            && path.extension().is_some_and(|e| e == "md")
            && let Ok(text) = std::fs::read_to_string(&path)
            && let Some((id, standing)) = parse_front_matter(&text)
        {
            rows.insert(id, standing);
        }
    }
}

/// The `id` and standing of a ticket file's `+++` front matter.
fn parse_front_matter(text: &str) -> Option<(String, Standing)> {
    let body = text.strip_prefix("+++")?;
    let (head, _) = body.split_once("\n+++")?;
    let t: toml::Table = head.parse().ok()?;
    let get = |k: &str| t.get(k).and_then(toml::Value::as_str);
    let id = get("id")?.to_owned();
    let standing = match (get("category"), get("outcome")) {
        (Some("done"), o) => Standing::Closed(o.unwrap_or("done").to_owned()),
        (_, Some(o)) => Standing::Closed(o.to_owned()),
        (Some(_), None) => Standing::Open,
        // No category: the standing is unreadable, never open.
        (None, None) => return None,
    };
    Some((id, standing))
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
}
