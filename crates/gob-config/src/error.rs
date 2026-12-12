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
