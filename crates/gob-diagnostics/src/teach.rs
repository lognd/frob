//! Teaching state: `[ui] teach` and the local `.frob/seen.toml` (docs/design/shared/cli-contract.md section 2.5).
//!
//! The first time a rule fires in a repository its full explain text is printed inline; the
//! state is a per-rule count in a disposable local file, so later runs print the one-line form.

// frob:ticket 01M3ZX7ZNF2PJ2E8WJH3CSCDFK

use std::collections::BTreeMap;
use std::path::Path;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// What the `[ui] teach` knob allows inline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TeachMode {
    /// Full text on a rule's first occurrence in the repository, the one-line form after.
    #[default]
    First,
    /// Never inline: help lines only.
    Never,
    /// Full text on every occurrence.
    Always,
}

impl FromStr for TeachMode {
    type Err = TeachError;

    /// Parse `first`, `never` or `always`; anything else is a typed error naming the value.
    fn from_str(s: &str) -> Result<Self, TeachError> {
        match s {
            "first" => Ok(Self::First),
            "never" => Ok(Self::Never),
            "always" => Ok(Self::Always),
            other => Err(TeachError::BadMode(other.to_owned())),
        }
    }
}

/// How one finding's explain text is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Disclosure {
    /// Print the full explain text inline.
    Full,
    /// Print only the one-line `= explain:` pointer.
    OneLine,
    /// Print no explain line (`teach = "never"`).
    Hidden,
}

impl Disclosure {
    /// The `= explain:` line body for `rule` run through `tool` (`frob`/`grimble`), if one is shown.
    pub fn explain_line(self, tool: &str, rule: &str) -> Option<String> {
        match self {
            Self::Full => Some(format!("{tool} explain {rule}")),
            Self::OneLine => Some(format!(
                "{tool} explain {rule} (shown in full on first occurrence)"
            )),
            Self::Hidden => None,
        }
    }
}

/// Failures reading or writing teaching state, or parsing the knob.
#[derive(Debug, thiserror::Error)]
pub enum TeachError {
    /// `[ui] teach` held something other than `first`, `never` or `always`.
    #[error("[ui] teach = {0:?} is not one of \"first\", \"never\", \"always\"")]
    BadMode(String),
    /// The seen file could not be read or written.
    #[error("seen file {path}: {source}")]
    Io {
        /// File involved.
        path: String,
        /// Underlying error.
        source: std::io::Error,
    },
    /// The seen file is not valid TOML of the expected shape.
    #[error("seen file {path} is not valid: {source}")]
    Parse {
        /// File involved.
        path: String,
        /// Underlying error.
        source: toml::de::Error,
    },
    /// The seen state could not be encoded.
    #[error("seen state could not be encoded: {0}")]
    Encode(#[from] toml::ser::Error),
}

/// Per-rule occurrence counts, persisted as `.frob/seen.toml`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct SeenStore {
    #[serde(default)]
    seen: BTreeMap<String, u32>,
}

/// The most bytes of `.frob/seen.toml` that are read; a larger file, a FIFO or a directory is an I/O error.
const MAX_SEEN_BYTES: u64 = 1024 * 1024;

impl SeenStore {
    /// Load the store at `path`; a missing file is an empty store.
    ///
    /// # Errors
    /// [`TeachError::Io`] on a read failure, [`TeachError::Parse`] on malformed content.
    // frob:ticket 01M91ZHNME6FFSXY6587AWKN9W
    pub fn load(path: &Path) -> Result<Self, TeachError> {
        let text = match gob_fs::read_regular_capped(path, MAX_SEEN_BYTES) {
            Ok(Some(t)) => t,
            Ok(None) => {
                tracing::debug!(path = %gob_path::Shown::of(path), "no seen file, starting empty");
                return Ok(Self::default());
            }
            Err(source) => {
                return Err(TeachError::Io {
                    path: gob_path::Shown::of(path).to_string(),
                    source,
                });
            }
        };
        toml::from_str(&text).map_err(|source| TeachError::Parse {
            path: gob_path::Shown::of(path).to_string(),
            source,
        })
    }

    /// Write the store to `path`, creating parent directories.
    ///
    /// # Errors
    /// [`TeachError::Io`] on a write failure, [`TeachError::Encode`] if encoding fails.
    pub fn save(&self, path: &Path) -> Result<(), TeachError> {
        let io = |source| TeachError::Io {
            path: gob_path::Shown::of(path).to_string(),
            source,
        };
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(io)?;
        }
        gob_fs::write_atomic(path, toml::to_string(self)?.as_bytes()).map_err(io)?;
        tracing::debug!(path = %gob_path::Shown::of(path), "seen file saved");
        Ok(())
    }

    /// How many times `rule` has been shown.
    pub fn count(&self, rule: &str) -> u32 {
        self.seen.get(rule).copied().unwrap_or(0)
    }

    /// Decide how to show `rule` under `mode` and record the occurrence (`Never` records nothing).
    pub fn disclose(&mut self, mode: TeachMode, rule: &str) -> Disclosure {
        match mode {
            TeachMode::Never => Disclosure::Hidden,
            TeachMode::Always => {
                let n = self.seen.entry(rule.to_owned()).or_insert(0);
                *n = n.saturating_add(1);
                Disclosure::Full
            }
            TeachMode::First => {
                let n = self.seen.entry(rule.to_owned()).or_insert(0);
                *n = n.saturating_add(1);
                if *n == 1 {
                    tracing::debug!(rule, "first occurrence, full explain");
                    Disclosure::Full
                } else {
                    Disclosure::OneLine
                }
            }
        }
    }

    /// Forget `rule` (or every rule when `None`), as `frob teach reset` does.
    pub fn reset(&mut self, rule: Option<&str>) {
        match rule {
            Some(r) => {
                self.seen.remove(r);
            }
            None => self.seen.clear(),
        }
        tracing::debug!(?rule, "seen state reset");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/gob-diagnostics/src/teach.rs::SeenStore.disclose
    #[test]
    fn first_prints_full_once_and_seen_file_records_it() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        let path = dir.join(".frob").join("seen.toml");
        let mut s = SeenStore::load(&path).unwrap();
        assert_eq!(s.disclose(TeachMode::First, "SYS003"), Disclosure::Full);
        s.save(&path).unwrap();
        let mut s = SeenStore::load(&path).unwrap();
        assert_eq!(s.count("SYS003"), 1);
        let d = s.disclose(TeachMode::First, "SYS003");
        assert_eq!(d, Disclosure::OneLine);
        assert_eq!(
            d.explain_line("grimble", "SYS003").unwrap(),
            "grimble explain SYS003 (shown in full on first occurrence)"
        );
    }

    // frob:tests crates/gob-diagnostics/src/teach.rs::TeachMode.from_str
    #[test]
    fn never_hides_and_always_repeats_full() {
        let mut s = SeenStore::default();
        for _ in 0..3 {
            assert_eq!(s.disclose(TeachMode::Never, "R"), Disclosure::Hidden);
        }
        assert_eq!(s.count("R"), 0);
        for _ in 0..3 {
            assert_eq!(s.disclose(TeachMode::Always, "R"), Disclosure::Full);
        }
        assert_eq!("never".parse::<TeachMode>().unwrap(), TeachMode::Never);
        assert!("sometimes".parse::<TeachMode>().is_err());
    }

    // frob:tests crates/gob-diagnostics/src/teach.rs::SeenStore.reset
    #[test]
    fn reset_one_or_all_restores_first_occurrence() {
        let mut s = SeenStore::default();
        s.disclose(TeachMode::First, "A");
        s.disclose(TeachMode::First, "B");
        s.reset(Some("A"));
        assert_eq!(s.disclose(TeachMode::First, "A"), Disclosure::Full);
        s.reset(None);
        assert_eq!(s.disclose(TeachMode::First, "B"), Disclosure::Full);
    }

    // frob:tests crates/gob-diagnostics/src/teach.rs::SeenStore.disclose
    #[test]
    fn a_maxed_seen_count_saturates_instead_of_overflowing() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("seen.toml");
        std::fs::write(&path, "[seen]\nR = 4294967295\n").unwrap();
        let mut s = SeenStore::load(&path).unwrap();
        assert_eq!(s.disclose(TeachMode::First, "R"), Disclosure::OneLine);
        assert_eq!(s.disclose(TeachMode::Always, "R"), Disclosure::Full);
        assert_eq!(s.count("R"), u32::MAX);
    }

    // frob:ticket 01M91ZHNME6FFSXY6587AWKN9W
    // frob:tests crates/gob-diagnostics/src/teach.rs::SeenStore.load
    #[test]
    fn an_oversized_seen_file_is_an_io_error_not_a_full_read() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("seen.toml");
        let big = vec![b'#'; usize::try_from(MAX_SEEN_BYTES).unwrap() + 1];
        std::fs::write(&path, big).unwrap();
        assert!(matches!(SeenStore::load(&path), Err(TeachError::Io { .. })));
    }

    // frob:ticket 01M91ZHNME6FFSXY6587AWKN9W
    // frob:tests crates/gob-diagnostics/src/teach.rs::SeenStore.load
    #[test]
    fn a_non_regular_seen_path_is_an_io_error() {
        let tmp = tempfile::tempdir().unwrap();
        assert!(matches!(
            SeenStore::load(tmp.path()),
            Err(TeachError::Io { .. })
        ));
    }
}
