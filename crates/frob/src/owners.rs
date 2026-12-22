//! The `[[owner]]` table of `frob.toml`, read for `ticket show` and `symbol list`.
// frob:ticket 01M9XJCJWTVC1DACQKH7GF21NR

use std::path::Path;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A third-party crate only the owner may depend on, and the grandfathered other users.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ban {
    /// The banned crate (`name*` is a family).
    #[serde(rename = "crate")]
    pub krate: String,
    /// Workspace crates still using it.
    pub allowed: Vec<String>,
}

/// One capability row of `[[owner]]` in `frob.toml`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OwnerRow {
    /// Words a ticket title is matched against.
    pub capability: String,
    /// Crates that may define the fn patterns and use the banned crates.
    pub owners: Vec<String>,
    /// Third-party crates only an owner may depend on.
    #[serde(default)]
    pub bans: Vec<Ban>,
    /// Fn names (`*` wildcard) only an owner may define.
    #[serde(default)]
    pub fn_patterns: Vec<String>,
    /// `crate::fn` definitions outside the owner that exist today.
    #[serde(default)]
    pub fn_allowed: Vec<String>,
}

/// The `[[owner]]` rows of `doc`; empty when the table is absent.
///
/// # Errors
///
/// `Invalid` naming the row problem (unknown field, wrong type) so a typo fails closed.
// frob:ticket 01MA236CGVD6CCJDCZCAZ6FCW6
pub fn from_document(
    doc: &gob_config::ConfigDocument,
) -> Result<Vec<OwnerRow>, gob_config::ConfigError> {
    let Some(value) = doc.raw("owner") else {
        return Ok(Vec::new());
    };
    value
        .clone()
        .try_into::<Vec<OwnerRow>>()
        .map_err(|e| gob_config::ConfigError::Invalid {
            table: "owner".to_owned(),
            message: e.to_string(),
        })
}

/// Every `[[owner]]` row of `<root>/frob.toml`; empty when the file is absent or the table malformed.
// frob:ticket 01MA236CGVD6CCJDCZCAZ6FCW6
pub fn load(root: &Path) -> Vec<OwnerRow> {
    let rows =
        gob_config::ConfigDocument::read(root, crate::PRODUCT).and_then(|doc| from_document(&doc));
    rows.unwrap_or_else(|e| {
        tracing::warn!(error = %e, "[[owner]] does not load");
        Vec::new()
    })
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
            bans: vec![],
            fn_allowed: vec![],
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
