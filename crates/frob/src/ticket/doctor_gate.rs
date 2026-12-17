//! The `ticket doctor` CI gate: the landed-but-open check and the ratchet baseline.
//!
//! `ticket-doctor-baseline.toml` holds, per issue code, how many issues the
//! ledger had when it was last written. `ticket doctor --ratchet` fails when any
//! code has more than that, so a count can only fall; `--update-baseline` writes
//! the file and refuses to raise a count.

// frob:ticket 01MA2P3JPFHZCPJAKQJZRKTPH7

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use frob_ledger::doctor::Issue;
use frob_ledger::index::ListFilter;
use frob_ledger::model::Category;
use gob_cli::{CliError, Refusal, RefusalClass};

use super::cli_err;

/// File name of the ratchet baseline under the repository root.
pub const BASELINE_FILE: &str = "ticket-doctor-baseline.toml";

/// The table of [`BASELINE_FILE`] that holds the per-code counts.
const TABLE: &str = "ticket-doctor";

/// One `E-DOCTOR-LANDED-OPEN` issue per open ticket that a commit on the base names (trailer, `ticket <ULID>`, `~ULID` or an added fragment).
///
/// # Errors
/// [`CliError`] when the base branch or its history cannot be read.
pub fn landed_open_issues(ledger: &frob_ledger::Ledger) -> Result<Vec<Issue>, CliError> {
    let base = frob_worktree::work::base_branch(ledger);
    let repo = ledger.repo();
    let remote = format!("origin/{base}");
    let Some(base_ref) = [remote, base]
        .into_iter()
        .find(|r| repo.rev_parse(r).is_ok())
    else {
        tracing::info!("no base ref; landed-but-open check skipped");
        return Ok(Vec::new());
    };
    let named = frob_land::named::scan(repo, &base_ref).map_err(CliError::internal)?;
    let mut issues = Vec::new();
    for s in ledger.list(&ListFilter::default()).map_err(cli_err)? {
        if s.category == Category::Done {
            continue;
        }
        if let Some(commit) = named.get(&s.id.to_string()) {
            issues.push(Issue {
                code: "E-DOCTOR-LANDED-OPEN".to_owned(),
                ticket: s.id,
                message: format!(
                    "{} is {} but {commit} on {base_ref} names it; `frob refresh` closes it, or close it with the landing evidence",
                    s.handle, s.category
                ),
            });
        }
    }
    Ok(issues)
}

/// How many times each code in `codes` occurs.
pub fn counts<'a>(codes: impl Iterator<Item = &'a str>) -> BTreeMap<String, usize> {
    let mut out = BTreeMap::new();
    for c in codes {
        *out.entry(c.to_owned()).or_default() += 1;
    }
    out
}

/// The counts stored in the baseline under `root`; empty when the file is absent.
///
/// # Errors
/// [`CliError`] when the baseline file exists but is unreadable or malformed.
pub fn read_baseline(root: &Path) -> Result<Option<BTreeMap<String, usize>>, CliError> {
    let path = root.join(BASELINE_FILE);
    let Ok(text) = std::fs::read_to_string(&path) else {
        return Ok(None);
    };
    let table: toml::Table = text
        .parse()
        .map_err(|e: toml::de::Error| CliError::Usage(format!("{BASELINE_FILE}: {e}")))?;
    let codes = table.get(TABLE).and_then(toml::Value::as_table);
    Ok(Some(
        codes
            .into_iter()
            .flatten()
            .filter_map(|(k, v)| Some((k.clone(), usize::try_from(v.as_integer()?).ok()?)))
            .collect(),
    ))
}

/// The codes whose current count exceeds the baseline, as `CODE: now N, baseline M`.
pub fn grown(now: &BTreeMap<String, usize>, base: &BTreeMap<String, usize>) -> Vec<String> {
    now.iter()
        .filter(|(c, n)| **n > base.get(*c).copied().unwrap_or(0))
        .map(|(c, n)| {
            format!(
                "{c}: now {n}, baseline {}",
                base.get(c).copied().unwrap_or(0)
            )
        })
        .collect()
}

/// The refusal for counts above the baseline.
pub fn ratchet_refusal(grown: &[String]) -> CliError {
    Refusal::new(
        "E-DOCTOR-RATCHET",
        RefusalClass::DomainNegative,
        format!(
            "ticket doctor issues grew past {BASELINE_FILE}: {}",
            grown.join("; ")
        ),
    )
    .with_remedy("fix the new issues; the baseline only ever shrinks")
    .into()
}

/// Write the baseline with the current counts; a count above an existing baseline is refused.
///
/// # Errors
/// [`CliError`] when a count is above the existing baseline, or the file cannot be written.
pub fn write_baseline(root: &Path, now: &BTreeMap<String, usize>) -> Result<(), CliError> {
    if let Some(base) = read_baseline(root)? {
        let up = grown(now, &base);
        if !up.is_empty() {
            return Err(ratchet_refusal(&up));
        }
    }
    let mut text = format!(
        "# Ratchet for `frob ticket doctor --ratchet`: issues per code; counts may only fall.\n[{TABLE}]\n"
    );
    for (code, n) in now {
        let _ = writeln!(text, "{code} = {n}");
    }
    std::fs::write(root.join(BASELINE_FILE), text).map_err(CliError::internal)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(pairs: &[(&str, usize)]) -> BTreeMap<String, usize> {
        pairs.iter().map(|(k, v)| ((*k).to_owned(), *v)).collect()
    }

    // frob:tests grown
    #[test]
    fn only_counts_above_the_baseline_or_new_codes_grow() {
        let base = m(&[("A", 2), ("B", 1)]);
        assert!(grown(&m(&[("A", 2), ("B", 0)]), &base).is_empty());
        assert_eq!(grown(&m(&[("A", 3)]), &base), ["A: now 3, baseline 2"]);
        assert_eq!(grown(&m(&[("C", 1)]), &base), ["C: now 1, baseline 0"]);
    }

    // frob:tests write_baseline
    #[test]
    fn the_baseline_round_trips_and_refuses_to_rise() {
        let dir = tempfile::tempdir().expect("tempdir");
        assert_eq!(read_baseline(dir.path()).expect("read"), None);
        write_baseline(dir.path(), &m(&[("A", 2)])).expect("create");
        assert_eq!(
            read_baseline(dir.path()).expect("read"),
            Some(m(&[("A", 2)]))
        );
        write_baseline(dir.path(), &m(&[("A", 1)])).expect("fall");
        assert!(write_baseline(dir.path(), &m(&[("A", 4)])).is_err());
    }

    // frob:tests counts
    #[test]
    fn counts_tally_each_code() {
        assert_eq!(
            counts(["A", "B", "A"].into_iter()),
            m(&[("A", 2), ("B", 1)])
        );
    }
}
