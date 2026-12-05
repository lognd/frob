//! The `[tickets] dir` of `frob.toml`, read leniently for crates that only classify paths.

use std::path::{Component, Path};

/// The ledger directory when `frob.toml` has no `[tickets] dir`.
pub const DEFAULT_LEDGER_DIR: &str = "tickets";

/// Why `dir` cannot name the ticket ledger directory, or `Ok` when it can.
///
/// The directory must be a non-empty relative path of plain components: `""`, `"."`, `".."`, an absolute path or a backslash would make
/// ordinary source files classify as ledger data, whose `frob:` directives are never scanned.
///
/// # Errors
/// A message naming what is wrong with `dir`.
// frob:ticket 01M91ZM0H4CA6E29BADKT18N56
pub fn validate_ledger_dir(dir: &str) -> Result<(), String> {
    let trimmed = dir.trim_matches('/');
    let plain = !trimmed.is_empty()
        && !dir.starts_with('/')
        && !dir.contains('\\')
        && trimmed.split('/').all(|c| !matches!(c, "" | "." | ".."))
        && Path::new(trimmed)
            .components()
            .all(|c| matches!(c, Component::Normal(_)));
    if plain {
        Ok(())
    } else {
        Err(format!(
            "`dir` = `{dir}` must be a non-empty relative path of plain directory names (no `.`, `..`, empty or absolute parts)"
        ))
    }
}

/// The `[tickets] dir` of `<root>/frob.toml`; [`DEFAULT_LEDGER_DIR`] when absent, unreadable or invalid (see [`validate_ledger_dir`]).
#[must_use]
pub fn ledger_dir(root: &Path) -> String {
    let dir = gob_fs::read_regular_capped(&root.join("frob.toml"), crate::load::MAX_CONFIG_BYTES)
        .ok()
        .flatten()
        .and_then(|text| text.parse::<toml::Table>().ok())
        .and_then(|t| t.get("tickets")?.get("dir")?.as_str().map(str::to_owned));
    if let Some(d) = dir.filter(|d| match validate_ledger_dir(d) {
        Ok(()) => true,
        Err(message) => {
            tracing::warn!(%message, "invalid [tickets] dir; using the default ledger dir");
            false
        }
    }) {
        tracing::debug!(dir = %d, "ledger dir read from frob.toml [tickets]");
        d
    } else {
        tracing::debug!(
            dir = DEFAULT_LEDGER_DIR,
            "no [tickets] dir; default ledger dir"
        );
        DEFAULT_LEDGER_DIR.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/gob-config/src/ledger_dir.rs::ledger_dir
    #[test]
    fn the_ledger_dir_is_configurable_and_defaults() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(ledger_dir(dir.path()), "tickets");
        std::fs::write(dir.path().join("frob.toml"), "[tickets]\ndir = \"pm\"\n").unwrap();
        assert_eq!(ledger_dir(dir.path()), "pm");
    }

    // frob:tests crates/gob-config/src/ledger_dir.rs::validate_ledger_dir
    #[test]
    fn plain_relative_dirs_validate() {
        for ok in ["tickets", "pm/tickets", "tickets/"] {
            assert!(validate_ledger_dir(ok).is_ok(), "{ok}");
        }
    }

    // frob:tests crates/gob-config/src/ledger_dir.rs::validate_ledger_dir
    #[test]
    fn each_degenerate_dir_is_rejected() {
        for bad in [
            "", ".", "./", "/", "..", "../x", "a/../b", "a//b", "/abs", "a\\b",
        ] {
            assert!(validate_ledger_dir(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn an_invalid_configured_dir_falls_back_to_the_default() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("frob.toml"), "[tickets]\ndir = \".\"\n").unwrap();
        assert_eq!(ledger_dir(dir.path()), "tickets");
    }
}
