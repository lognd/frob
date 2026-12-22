//! The ticketed native-vs-GRL divergence ledger (GRL v2 slice S8, `docs/design/shared/grl-v2/06-parity.md`
//! section 3): `parity-divergences.toml` names every accepted difference between a native rule and its
//! GRL form. An entry carries the rule, the side that over-reports, a path pattern and optional line, a
//! reason, a ticket ULID and an optional expiry. [`Ledger::validate`] rejects a malformed, closed or
//! unknown ticket and an expired entry; the harness (`crate::parity`) fails an entry that no longer differs.

// frob:ticket 01MADZH23Z9J7S0QC18494G0KM

use std::collections::BTreeSet;
use std::path::Path;

use gob_ticket_standing::Lookup;
use serde::Deserialize;

use crate::parity::{Observed, Side};

/// The ledger's file name at the repository root.
pub const LEDGER_FILE: &str = "parity-divergences.toml";

/// Largest ledger file read.
const MAX_LEDGER_BYTES: u64 = 1 << 20;

/// One accepted divergence.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Divergence {
    /// Unique entry id, for messages.
    pub id: String,
    /// The rule code the entry is about.
    pub rule: String,
    /// The side that over-reports: `native` or `grl`.
    pub side: Side,
    /// Path pattern: an exact path, or a prefix ending in `*`.
    pub path: String,
    /// The 1-based line the over-reported finding sits on; absent matches any line.
    #[serde(default)]
    pub line: Option<u32>,
    /// Why the two forms differ.
    pub reason: String,
    /// ULID of the open ticket that tracks removing the divergence.
    pub ticket: String,
    /// Last day (`YYYY-MM-DD`) the entry is valid; absent never expires.
    #[serde(default)]
    pub expires: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    #[serde(default)]
    divergence: Vec<Divergence>,
}

/// The parsed ledger.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ledger {
    /// The entries, in file order.
    pub entries: Vec<Divergence>,
}

/// Whether `word` is a whole ULID (Crockford base32, uppercase).
fn is_ulid(word: &str) -> bool {
    word.len() == 26
        && word.chars().all(|c| {
            c.is_ascii_digit() || (c.is_ascii_uppercase() && !matches!(c, 'I' | 'L' | 'O' | 'U'))
        })
}

/// Whether `d` is `YYYY-MM-DD` with a plausible month and day.
fn is_date(d: &str) -> bool {
    let b = d.as_bytes();
    let digits = |r: std::ops::Range<usize>| b[r].iter().all(u8::is_ascii_digit);
    if b.len() != 10
        || b[4] != b'-'
        || b[7] != b'-'
        || !digits(0..4)
        || !digits(5..7)
        || !digits(8..10)
    {
        return false;
    }
    let month: u32 = d[5..7].parse().unwrap_or(0);
    let day: u32 = d[8..10].parse().unwrap_or(0);
    (1..=12).contains(&month) && (1..=31).contains(&day)
}

impl Divergence {
    /// Whether this entry covers the one-sided finding `o` reported by `side`.
    // frob:ticket 01MADZH23Z9J7S0QC18494G0KM
    #[must_use]
    pub fn covers(&self, side: Side, o: &Observed) -> bool {
        self.side == side
            && self.rule == o.rule
            && self.line.is_none_or(|l| l == o.line)
            && self.path_matches(&o.path)
    }

    /// Whether the path pattern matches `path`.
    // frob:ticket 01MADZH23Z9J7S0QC18494G0KM
    #[must_use]
    pub fn path_matches(&self, path: &str) -> bool {
        match self.path.strip_suffix('*') {
            Some(prefix) => path.starts_with(prefix),
            None => self.path == path,
        }
    }
}

impl Ledger {
    /// Parse ledger text.
    ///
    /// # Errors
    /// The text is not valid TOML of the ledger shape (unknown keys are errors).
    // frob:ticket 01MADZH23Z9J7S0QC18494G0KM
    pub fn parse(text: &str) -> Result<Self, String> {
        let file: File = toml::from_str(text).map_err(|e| format!("{LEDGER_FILE}: {e}"))?;
        Ok(Self {
            entries: file.divergence,
        })
    }

    /// Read the ledger at `<root>/parity-divergences.toml`; a missing file is an empty ledger.
    ///
    /// # Errors
    /// The file cannot be read or does not parse.
    // frob:ticket 01MADZH23Z9J7S0QC18494G0KM
    pub fn load(root: &Path) -> Result<Self, String> {
        match gob_fs::read_regular_capped(&root.join(LEDGER_FILE), MAX_LEDGER_BYTES) {
            Ok(Some(text)) => Self::parse(&text),
            Ok(None) => Ok(Self::default()),
            Err(e) => Err(format!("{LEDGER_FILE}: {e}")),
        }
    }

    /// The entries of `rule` whose path pattern matches one of `paths`: what one parity run must account for.
    // frob:ticket 01MADZH23Z9J7S0QC18494G0KM
    #[must_use]
    pub fn applicable(&self, rule: &str, paths: &[&str]) -> Vec<Divergence> {
        self.entries
            .iter()
            .filter(|d| d.rule == rule && paths.iter().any(|p| d.path_matches(p)))
            .cloned()
            .collect()
    }

    /// Every problem with the ledger: duplicate ids, empty fields, a malformed ticket, a ticket that is
    /// closed, missing or unreadable (`standing` answers for a full ULID), a malformed or past expiry
    /// (`today` is `YYYY-MM-DD`; an entry is valid through its `expires` day).
    // frob:ticket 01MADZH23Z9J7S0QC18494G0KM
    #[must_use]
    pub fn validate(&self, standing: impl Fn(&str) -> Lookup, today: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut seen = BTreeSet::new();
        for d in &self.entries {
            let id = &d.id;
            if id.trim().is_empty() || !seen.insert(id.as_str()) {
                out.push(format!("divergence id {id:?} is empty or repeated"));
            }
            if d.rule.trim().is_empty() || d.path.trim().is_empty() || d.reason.trim().is_empty() {
                out.push(format!("{id}: rule, path and reason must be non-empty"));
            }
            if is_ulid(&d.ticket) {
                match standing(&d.ticket) {
                    Lookup::Open => {}
                    Lookup::Closed(outcome) => out.push(format!(
                        "{id}: ticket {} is closed ({outcome}); fix the divergence and delete the entry",
                        d.ticket
                    )),
                    Lookup::Missing => {
                        out.push(format!("{id}: ticket {} does not exist", d.ticket));
                    }
                    Lookup::Unreadable(why) => {
                        out.push(format!("{id}: ticket {} is unreadable ({why})", d.ticket));
                    }
                }
            } else {
                out.push(format!("{id}: ticket {:?} is not a ULID", d.ticket));
            }
            if let Some(e) = &d.expires {
                if !is_date(e) {
                    out.push(format!("{id}: expires {e:?} is not YYYY-MM-DD"));
                } else if e.as_str() < today {
                    out.push(format!(
                        "{id}: expired on {e}; fix the divergence or renew with a ticket"
                    ));
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TICKET: &str = "01MADZH23Z9J7S0QC18494G0KM";

    fn entry(extra: &str) -> String {
        format!(
            "[[divergence]]\nid = \"D1\"\nrule = \"X001\"\nside = \"native\"\npath = \"src/*\"\nreason = \"why\"\nticket = \"{TICKET}\"\n{extra}"
        )
    }

    fn open(_: &str) -> Lookup {
        Lookup::Open
    }

    // frob:tests crates/frob-check/src/parity_ledger.rs::parse
    #[test]
    fn a_ledger_parses_and_unknown_keys_and_sides_are_errors() {
        let l = Ledger::parse(&entry("line = 3\n")).unwrap();
        assert_eq!(l.entries.len(), 1);
        assert_eq!(l.entries[0].line, Some(3));
        assert!(Ledger::parse("").unwrap().entries.is_empty());
        assert!(Ledger::parse(&entry("bogus = 1\n")).is_err());
        assert!(Ledger::parse(&entry("").replace("native", "both")).is_err());
    }

    // frob:tests crates/frob-check/src/parity_ledger.rs::validate
    #[test]
    fn validate_rejects_bad_closed_missing_and_expired_tickets() {
        let ok = Ledger::parse(&entry("expires = \"2027-01-01\"\n")).unwrap();
        assert!(ok.validate(open, "2026-12-22").is_empty());
        assert!(ok.validate(open, "2027-01-01").is_empty());
        assert_eq!(ok.validate(open, "2027-01-02").len(), 1);
        let closed = ok.validate(|_| Lookup::Closed("fixed".into()), "2026-12-22");
        assert!(closed[0].contains("closed"), "{closed:?}");
        let missing = ok.validate(|_| Lookup::Missing, "2026-12-22");
        assert!(missing[0].contains("does not exist"), "{missing:?}");
        let bad = Ledger::parse(&entry("").replace(TICKET, "not-a-ulid")).unwrap();
        assert!(bad.validate(open, "2026-12-22")[0].contains("not a ULID"));
        let date = Ledger::parse(&entry("expires = \"soon\"\n")).unwrap();
        assert!(date.validate(open, "2026-12-22")[0].contains("YYYY-MM-DD"));
        let dup = Ledger::parse(&format!("{}{}", entry(""), entry(""))).unwrap();
        assert!(dup.validate(open, "2026-12-22")[0].contains("repeated"));
    }

    // frob:tests crates/frob-check/src/parity_ledger.rs::covers
    #[test]
    fn an_entry_covers_by_side_rule_path_pattern_and_line() {
        let l = Ledger::parse(&entry("line = 3\n")).unwrap();
        let d = &l.entries[0];
        let o = |rule: &str, path: &str, line| Observed {
            rule: rule.to_owned(),
            path: path.to_owned(),
            line,
        };
        assert!(d.covers(Side::Native, &o("X001", "src/a.rs", 3)));
        assert!(!d.covers(Side::Grl, &o("X001", "src/a.rs", 3)));
        assert!(!d.covers(Side::Native, &o("X001", "src/a.rs", 4)));
        assert!(!d.covers(Side::Native, &o("X002", "src/a.rs", 3)));
        assert!(!d.covers(Side::Native, &o("X001", "lib/a.rs", 3)));
        assert_eq!(l.applicable("X001", &["src/a.rs"]).len(), 1);
        assert!(l.applicable("X001", &["lib/a.rs"]).is_empty());
    }

    // frob:tests crates/frob-check/src/parity_ledger.rs::load
    #[test]
    fn load_reads_the_file_and_a_missing_file_is_empty() {
        let dir = tempfile::tempdir().unwrap();
        assert!(Ledger::load(dir.path()).unwrap().entries.is_empty());
        std::fs::write(dir.path().join(LEDGER_FILE), entry("")).unwrap();
        assert_eq!(Ledger::load(dir.path()).unwrap().entries.len(), 1);
    }
}
