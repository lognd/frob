//! The spawn allowlist and path resolution.

use std::path::PathBuf;

use gob_path::Shown;

use crate::ExecError;

/// A program frob may spawn; nothing outside this enum can be executed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Program {
    /// The `git` binary.
    Git,
    /// The `cargo` binary.
    Cargo,
    /// A repo hook script at the given path.
    Hook {
        /// Path to the hook executable.
        path: PathBuf,
    },
    /// A sibling goblin binary (for example `grimble`), next to the current
    /// executable or on `PATH`.
    Sibling {
        /// Binary name.
        name: String,
    },
    /// A resolved process pack: an absolute path outside the work tree (see [`crate::ProcessPack`]).
    Pack {
        /// Absolute path to the executable.
        path: PathBuf,
    },
    /// A configured external tool found on `PATH`.
    Tool {
        /// Binary name.
        name: String,
    },
}

impl Program {
    /// The program for a configured command name: `git` is [`Self::Git`] (so it gets the git hardening), anything else a [`Self::Tool`] looked up on `PATH`.
    #[must_use]
    pub fn for_command(name: &str) -> Self {
        if name == "git" {
            Self::Git
        } else {
            Self::Tool {
                name: name.to_owned(),
            }
        }
    }

    /// Short human-readable label used in logs and errors.
    pub fn label(&self) -> String {
        match self {
            Self::Git => "git".to_owned(),
            Self::Cargo => "cargo".to_owned(),
            Self::Hook { path } => format!("hook:{}", Shown::with_home(path, None)),
            Self::Pack { path } => format!("pack:{}", Shown::with_home(path, None)),
            Self::Sibling { name } | Self::Tool { name } => name.clone(),
        }
    }

    /// Resolve to an executable path.
    ///
    /// # Errors
    /// [`ExecError::NotAllowed`] for an empty or path-like name, and
    /// [`ExecError::NotFound`] when the program cannot be located.
    pub fn resolve(&self) -> Result<PathBuf, ExecError> {
        match self {
            Self::Git => which_name("git"),
            Self::Cargo => which_name("cargo"),
            Self::Hook { path } | Self::Pack { path } => {
                if path.is_file() {
                    Ok(path.clone())
                } else {
                    Err(ExecError::NotFound {
                        program: self.label(),
                    })
                }
            }
            Self::Tool { name } => bare_name(name).and_then(which_name),
            Self::Sibling { name } => crate::discover::find_sibling(name).map(|s| s.path),
        }
    }
}

/// Reject empty names and names containing path separators.
pub(crate) fn bare_name(name: &str) -> Result<&str, ExecError> {
    // On Windows `C:tool` is a drive-relative path, not a bare name.
    if name.is_empty() || name.contains(['/', '\\']) || (cfg!(windows) && name.contains(':')) {
        return Err(ExecError::NotAllowed {
            program: name.to_owned(),
        });
    }
    Ok(name)
}

/// `PATH` lookup mapping failure to [`ExecError::NotFound`].
///
/// Only absolute `PATH` entries are searched: an empty or relative entry means "the current
/// directory", where a candidate work tree could plant a binary named like the tool.
// frob:ticket 01M96B986ZXAX0252SW8HFPHB0
fn which_name(name: &str) -> Result<PathBuf, ExecError> {
    let not_found = || ExecError::NotFound {
        program: name.to_owned(),
    };
    let path = std::env::var_os("PATH").ok_or_else(not_found)?;
    let cwd = std::env::current_dir().map_err(|_| not_found())?;
    which_in_absolute(name, &path, &cwd).ok_or_else(not_found)
}

/// Resolve `name` in the absolute directories of the `PATH` value `path`, relative to `cwd`.
// frob:ticket 01M96B986ZXAX0252SW8HFPHB0
fn which_in_absolute(name: &str, path: &std::ffi::OsStr, cwd: &std::path::Path) -> Option<PathBuf> {
    let kept = crate::discover::path_dirs(path);
    // An empty search path would read as "the current directory" to `which`: nothing absolute, nothing found.
    if kept.is_empty() {
        return None;
    }
    let dirs = std::env::join_paths(kept).ok()?;
    which::which_in(name, Some(dirs), cwd).ok()
}

#[cfg(test)]
mod tests {
    use super::which_in_absolute;

    /// Write an executable named `plant` into `dir`.
    fn plant(dir: &std::path::Path) {
        let name = if cfg!(windows) { "plant.exe" } else { "plant" };
        let file = dir.join(name);
        std::fs::write(&file, b"x").expect("write");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).expect("chmod");
        }
    }

    // frob:ticket 01M96B986ZXAX0252SW8HFPHB0
    // frob:tests crates/gob-exec/src/program.rs::which_in_absolute
    #[test]
    fn a_relative_or_empty_path_entry_never_resolves_a_planted_binary() {
        let dir = tempfile::tempdir().expect("tempdir");
        plant(dir.path());
        for entry in [".", "", "./"] {
            assert_eq!(
                which_in_absolute("plant", std::ffi::OsStr::new(entry), dir.path()),
                None,
                "{entry:?}"
            );
        }
        let absolute = dir.path().as_os_str();
        assert!(which_in_absolute("plant", absolute, std::path::Path::new(".")).is_some());
    }
}
