//! Typed errors for config loading, materializing and checking.

use std::path::PathBuf;

/// Why config could not be loaded, written or checked.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    /// The config file could not be read or written.
    #[error("cannot access {}: {source}", gob_path::Shown::with_home(path, None))]
    Io {
        /// File involved.
        path: PathBuf,
        /// Underlying error.
        source: std::io::Error,
    },
    /// The config file is not valid TOML.
    #[error("cannot parse {}: {message}", gob_path::Shown::with_home(path, None))]
    Parse {
        /// File involved.
        path: PathBuf,
        /// Parser message.
        message: String,
    },
    /// A key is not declared by its table.
    #[error("unknown key `{key}` in [{table}]{}{}", at_text(at.as_deref()), suggestion_text(suggestion.as_deref()))]
    UnknownKey {
        /// Table the key was found in.
        table: String,
        /// The offending key.
        key: String,
        /// Nearest valid key by edit distance, when one is close enough.
        suggestion: Option<String>,
        /// Where the key sits, as `file:line:column`, when the loader knows.
        at: Option<String>,
    },
    /// A top-level table of the host config that no product reads.
    #[error(
        "unknown table `[{table}]` in {}; no product reads it (check the spelling or delete it)",
        gob_path::Shown::with_home(path, None)
    )]
    UnknownTable {
        /// The table name.
        table: String,
        /// File it was found in.
        path: PathBuf,
    },
    /// Old-layout files that are still present (config-consolidation.md section 5).
    #[error("E-CONFIG-OLD-FILE: {}\n\ndelete {}; its content now lives in the file named", old_file_lines(files), if files.len() == 1 { "it" } else { "them" })]
    OldFile {
        /// Each old path with where its content lives now.
        files: Vec<(String, String)>,
    },
    /// A table exists but has the wrong shape or a value of the wrong type.
    #[error("invalid [{table}]: {message}")]
    Invalid {
        /// Table involved.
        table: String,
        /// What is wrong.
        message: String,
    },
}

// frob:ticket 01M9MHQ50SPN9PB6HP9YW8C588
fn at_text(at: Option<&str>) -> String {
    at.map_or_else(String::new, |a| format!(" at {a}"))
}

fn suggestion_text(suggestion: Option<&str>) -> String {
    suggestion.map_or_else(String::new, |s| format!("; did you mean `{s}`?"))
}

/// One line per old file: `path (now: replacement)`.
// frob:ticket 01MA236CGVD6CCJDCZCAZ6FCW6
fn old_file_lines(files: &[(String, String)]) -> String {
    files
        .iter()
        .map(|(path, becomes)| format!("{path} (now: {becomes})"))
        .collect::<Vec<_>>()
        .join("\n")
}
