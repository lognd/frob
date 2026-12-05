//! File roles: the one structural classification of what a walked file is (D91).
//!
//! The ticket ledger tree (the `[tickets] dir` the caller passes; gob-walk never reads `frob.toml`) is data written through the ledger
//! write path. Text in it, such as a quoted `frob:waive`, is never a live directive. Directive and
//! comment scanning asks [`Roles::role`] and skips [`FileRole::Ledger`] files; ledger-specific
//! rules (`TICK*`, `PM*`, privacy) read the ledger directly and are unaffected.

/// The ledger directory when `frob.toml` has no `[tickets] dir`.
pub const DEFAULT_LEDGER_DIR: &str = "tickets";

/// What a file is to the checker, decided once from its path and the configured ledger directory.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FileRole {
    /// Ordinary repository content: code, docs, config.
    Source,
    /// A file under the ticket ledger tree: data, never a source of live directives.
    Ledger,
}

impl FileRole {
    /// True when comments in a file of this role are scanned for directives.
    #[must_use]
    pub fn scans_directives(self) -> bool {
        matches!(self, Self::Source)
    }
}

/// Classifies repository-relative paths by [`FileRole`] for one configured ledger directory.
#[derive(Clone, Debug)]
pub struct Roles {
    ledger_dir: String,
}

impl Roles {
    /// Roles for the ledger directory `ledger_dir` (relative to the repository root).
    ///
    /// A directory that is not a plain relative path (`.`, `..`, absolute, with an empty or backslash part) classifies nothing as
    /// ledger, so a hostile `[tickets] dir` cannot exempt source files from directive scanning.
    #[must_use]
    // frob:ticket 01M91ZM0H4CA6E29BADKT18N56
    pub fn new(ledger_dir: &str) -> Self {
        let trimmed = ledger_dir.trim_matches('/');
        let plain = !ledger_dir.starts_with('/')
            && !trimmed.contains('\\')
            && trimmed.split('/').all(|c| !matches!(c, "" | "." | ".."));
        if !plain {
            tracing::warn!(
                dir = ledger_dir,
                "ledger dir is not a plain relative path; no file is classified as ledger"
            );
        }
        Self {
            ledger_dir: if plain {
                trimmed.to_owned()
            } else {
                String::new()
            },
        }
    }

    /// The role of `path` (repository-relative, `/` separated).
    ///
    /// A directory matches whole path components, so `tickets-old/x` is not ledger content.
    #[must_use]
    pub fn role(&self, path: &str) -> FileRole {
        let ledger = !self.ledger_dir.is_empty()
            && path
                .strip_prefix(self.ledger_dir.as_str())
                .is_some_and(|rest| rest.starts_with('/'));
        if ledger {
            tracing::trace!(path, "ledger file: not scanned for directives");
            FileRole::Ledger
        } else {
            FileRole::Source
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ledger_files_match_whole_components_and_are_not_scanned() {
        let roles = Roles::new("tickets/");
        assert_eq!(roles.role("tickets/X/ticket.md"), FileRole::Ledger);
        assert!(!roles.role("tickets/X/ticket.md").scans_directives());
        assert_eq!(roles.role("tickets-old/x.md"), FileRole::Source);
        assert_eq!(roles.role("src/tickets/x.rs"), FileRole::Source);
        assert_eq!(roles.role("tickets"), FileRole::Source);
        assert!(roles.role("src/lib.rs").scans_directives());
    }

    #[test]
    fn a_degenerate_ledger_dir_classifies_nothing_as_ledger() {
        for bad in [".", "./", "..", "../x", "a//b", "/abs", "a\\b", ""] {
            assert_eq!(
                Roles::new(bad).role("src/lib.rs"),
                FileRole::Source,
                "{bad}"
            );
            assert_eq!(Roles::new(bad).role("x/y.md"), FileRole::Source, "{bad}");
        }
    }

    /// A temp repo whose `frob.toml` names `pm` as the ledger dir.
    fn repo_with_ledger_dir_in_frob_toml() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("frob.toml"), "[tickets]\ndir = \"pm\"\n").unwrap();
        dir
    }

    // frob:ticket 01M4M52WVPN2J5P3W4GPNE5PK9
    #[test]
    fn the_ledger_dir_comes_from_the_caller_not_from_frob_toml() {
        let _dir = repo_with_ledger_dir_in_frob_toml();
        let roles = Roles::new(DEFAULT_LEDGER_DIR);
        assert_eq!(roles.role("pm/A/ticket.md"), FileRole::Source);
        assert_eq!(roles.role("tickets/A/ticket.md"), FileRole::Ledger);
    }

    // frob:ticket 01M4M52WVPN2J5P3W4GPNE5PK9
    #[test]
    fn a_caller_supplied_ledger_dir_marks_its_tickets_as_ledger() {
        assert_eq!(Roles::new("pm").role("pm/A/ticket.md"), FileRole::Ledger);
    }
}
