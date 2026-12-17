//! The `[[owner]]` table of `frob.toml` at the repository root: one row per capability with its owner
//! crates, banned third-party crates and owner-only fn-name patterns.
// frob:ticket 01M9XJCJWTVC1DACQKH7GF21NR

use std::path::PathBuf;

use serde::Deserialize;

/// A third-party crate only the owner may depend on, and the grandfathered other users.
#[derive(Deserialize)]
pub struct Ban {
    #[serde(rename = "crate")]
    pub krate: String,
    pub allowed: Vec<String>,
}

/// One capability row of `[[owner]]` in `frob.toml`.
#[derive(Deserialize)]
pub struct Row {
    pub capability: String,
    pub owners: Vec<String>,
    #[serde(default)]
    pub bans: Vec<Ban>,
    #[serde(default)]
    pub fn_patterns: Vec<String>,
    #[serde(default)]
    pub fn_allowed: Vec<String>,
}

#[derive(Deserialize)]
struct Table {
    owner: Vec<Row>,
}

/// The repository root.
pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Every `[[owner]]` row of `frob.toml`; panics with the parse error when the file is malformed.
// frob:ticket 01M9XJCJWTVC1DACQKH7GF21NR
pub fn load() -> Vec<Row> {
    let text = std::fs::read_to_string(root().join("frob.toml")).expect("read frob.toml");
    toml::from_str::<Table>(&text)
        .expect("frob.toml [[owner]] parses")
        .owner
}

/// Whether `name` matches `pattern`, where `*` stands for any run of characters.
// frob:ticket 01M9XJCJWTVC1DACQKH7GF21NR
pub fn glob_match(pattern: &str, name: &str) -> bool {
    let parts: Vec<&str> = pattern.split('*').collect();
    let [first, middle @ .., last] = &parts[..] else {
        return pattern == name;
    };
    let Some(mut rest) = name.strip_prefix(first) else {
        return false;
    };
    for part in middle {
        let Some(at) = rest.find(part) else {
            return false;
        };
        rest = &rest[at + part.len()..];
    }
    parts.len() == 1 && rest.is_empty() || parts.len() > 1 && rest.ends_with(last)
}
