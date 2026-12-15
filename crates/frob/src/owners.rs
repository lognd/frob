//! The owner table `owners.toml` at the repository root, read for `ticket show` and `find`.
// frob:ticket 01M9XJCJWTVC1DACQKH7GF21NR

use std::path::Path;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// One capability row of `owners.toml`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct OwnerRow {
    /// Words a ticket title is matched against.
    pub capability: String,
    /// Crates that may define the fn patterns and use the banned crates.
    pub owners: Vec<String>,
    /// Fn names (`*` wildcard) only an owner may define.
    #[serde(default)]
    pub fn_patterns: Vec<String>,
}

#[derive(Deserialize)]
struct Table {
    owner: Vec<OwnerRow>,
}

/// Every row of `<root>/owners.toml`; empty when the file is absent or malformed.
// frob:ticket 01M9XJCJWTVC1DACQKH7GF21NR
pub fn load(root: &Path) -> Vec<OwnerRow> {
    let Ok(text) = std::fs::read_to_string(root.join("owners.toml")) else {
        return Vec::new();
    };
    toml::from_str::<Table>(&text).map_or_else(
        |e| {
            tracing::warn!(error = %e, "owners.toml does not parse");
            Vec::new()
        },
        |t| t.owner,
    )
}

/// Lowercased alphanumeric words of `text`.
fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// The rows whose capability shares a word with `text` (case-insensitive), ignoring filler words.
// frob:ticket 01M9XJCJWTVC1DACQKH7GF21NR
pub fn matching<'a>(rows: &'a [OwnerRow], text: &str) -> Vec<&'a OwnerRow> {
    const FILLER: [&str; 4] = ["and", "the", "of", "a"];
    let given = words(text);
    rows.iter()
        .filter(|r| {
            words(&r.capability)
                .iter()
                .any(|w| !FILLER.contains(&w.as_str()) && given.contains(w))
        })
        .collect()
}

/// The `Owners` section lines for `rows`; empty when there are none.
// frob:ticket 01M9XJCJWTVC1DACQKH7GF21NR
pub fn section(rows: &[OwnerRow]) -> Vec<String> {
    if rows.is_empty() {
        return Vec::new();
    }
    let mut out = vec![String::new(), "Owners".to_owned()];
    for r in rows {
        let fns = if r.fn_patterns.is_empty() {
            String::new()
        } else {
            format!("  (fns: {})", r.fn_patterns.join(", "))
        };
        out.push(format!("  {}: {}{fns}", r.capability, r.owners.join(", ")));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(cap: &str) -> OwnerRow {
        OwnerRow {
            capability: cap.into(),
            owners: vec!["gob-time".into()],
            fn_patterns: vec![],
        }
    }

    #[test]
    fn a_title_word_selects_the_row_case_insensitively() {
        let rows = [row("time and dates"), row("git")];
        let hit = matching(&rows, "Parse DATES in the ledger");
        assert_eq!(hit.len(), 1);
        assert_eq!(hit[0].capability, "time and dates");
        assert!(matching(&rows, "and the").is_empty());
    }
}
