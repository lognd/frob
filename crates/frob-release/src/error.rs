//! Typed, teaching errors for the changelog compile.

use gob_path::Shown;
use std::path::PathBuf;

use crate::fragment::Kind;

/// One problem with one fragment file; the message names the file and the remedy.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum FragmentError {
    /// The file name is not `<ulid>.<type>.md`.
    #[error(
        "changelog.d/{file}: name must be `<ulid>.<type>.md` ({why}); rename it, e.g. `frob ticket show` gives the ULID"
    )]
    BadName {
        /// File name inside changelog.d.
        file: String,
        /// What is wrong with the name.
        why: String,
    },
    /// The type segment is not one of the known types.
    #[error(
        "changelog.d/{file}: unknown type `{got}`; valid types are {}",
        Kind::valid_list()
    )]
    UnknownType {
        /// File name inside changelog.d.
        file: String,
        /// The type segment found.
        got: String,
    },
    /// The ULID does not resolve to a ticket in the ledger.
    #[error(
        "changelog.d/{file}: ULID {ulid} is not a ticket in the ledger; name the fragment after the ticket that shipped the change"
    )]
    UnknownTicket {
        /// File name inside changelog.d.
        file: String,
        /// The ULID that did not resolve.
        ulid: String,
    },
    /// The body starts with `word:` that is a near-miss of a product name.
    #[error(
        "changelog.d/{file}: unknown product prefix `{got}:`, did you mean `{suggestion}:`? (products: {}; to keep the text, reword it so it does not start with a word and colon)",
        products.join(", ")
    )]
    UnknownProduct {
        /// File name inside changelog.d.
        file: String,
        /// The prefix word found.
        got: String,
        /// The nearest product.
        suggestion: String,
        /// The products of this repository (`[release] products`).
        products: Vec<String>,
    },
    /// A second lead notice: a release section takes at most one.
    #[error(
        "changelog.d/{file}: a release section takes at most one `notice` fragment and `{first}` is already one; change this one to another type or delete it"
    )]
    SecondNotice {
        /// File name inside changelog.d.
        file: String,
        /// The notice fragment that keeps the lead.
        first: String,
    },
    /// The body has no text.
    #[error(
        "changelog.d/{file}: empty fragment; write one or two user-facing sentences, optionally prefixed `frob:`"
    )]
    Empty {
        /// File name inside changelog.d.
        file: String,
    },
    /// The body has a non-ASCII character.
    #[error(
        "changelog.d/{file}: non-ASCII character at byte {at}; this repository is ASCII only, rewrite it"
    )]
    NonAscii {
        /// File name inside changelog.d.
        file: String,
        /// Byte offset of the first offender.
        at: usize,
    },
    /// The text would be read as structure of the compiled file, not as a sentence.
    #[error(
        "changelog.d/{file}: the text starts with `#` or holds an HTML comment opener, which the compiled CHANGELOG.md would read as a heading or marker; reword it"
    )]
    Markup {
        /// File name inside changelog.d.
        file: String,
    },
    /// The file still holds git merge-conflict markers.
    #[error(
        "changelog.d/{file}: unresolved merge-conflict markers (`<<<<<<<`, `=======`, `>>>>>>>`); keep one sentence, delete the marker lines, and `git add` the file"
    )]
    ConflictMarkers {
        /// File name inside changelog.d.
        file: String,
    },
    /// The file could not be read.
    #[error("changelog.d/{file}: cannot read ({reason})")]
    Unreadable {
        /// File name inside changelog.d.
        file: String,
        /// The I/O failure text.
        reason: String,
    },
}

impl FragmentError {
    /// The file name inside `changelog.d` this error is about.
    #[must_use]
    pub fn file(&self) -> &str {
        match self {
            Self::BadName { file, .. }
            | Self::UnknownType { file, .. }
            | Self::UnknownTicket { file, .. }
            | Self::UnknownProduct { file, .. }
            | Self::SecondNotice { file, .. }
            | Self::Empty { file }
            | Self::NonAscii { file, .. }
            | Self::Markup { file }
            | Self::ConflictMarkers { file }
            | Self::Unreadable { file, .. } => file,
        }
    }
}

/// Why `frob release changelog` refused or failed.
#[derive(Debug, thiserror::Error)]
pub enum ReleaseError {
    /// One or more fragments are invalid (all are listed).
    #[error("{} invalid changelog fragment(s):\n{}", .0.len(), lines(.0))]
    Fragments(Vec<FragmentError>),
    /// The version is not `MAJOR.MINOR.PATCH` with an optional `-pre`.
    #[error("invalid version `{0}`; use MAJOR.MINOR.PATCH, e.g. 0.532.0")]
    InvalidVersion(String),
    /// The date is not `YYYY-MM-DD`.
    #[error("invalid date `{0}`; use YYYY-MM-DD")]
    InvalidDate(String),
    /// CHANGELOG.md already has a section for this version.
    #[error(
        "CHANGELOG.md already has a section for {0}; pick the next version or restore the file"
    )]
    VersionExists(String),
    /// The `[release]` table could not be loaded or its values are unusable.
    #[error("release configuration: {0}")]
    Config(String),
    /// A compiled section no longer matches its integrity marker.
    #[error(
        "CHANGELOG.md section {0} was edited by hand; restore it from git, or fix the fragment and recompile (compiled sections are never hand-edited)"
    )]
    Tampered(String),
    /// A section after the header has no integrity marker.
    #[error(
        "CHANGELOG.md section `{0}` has no integrity marker; only compiled sections may follow the header (older history lives in CHANGELOG-v1.md)"
    )]
    Unmarked(String),
    /// A file operation failed.
    #[error("{op} {}: {reason}", Shown::of(path))]
    Io {
        /// What was attempted.
        op: &'static str,
        /// The path involved.
        path: PathBuf,
        /// The I/O failure text.
        reason: String,
    },
}

fn lines(errs: &[FragmentError]) -> String {
    errs.iter()
        .map(|e| format!("  {e}"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Why `frob ticket fragment` could not write a fragment; the message names the remedy.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum SkeletonError {
    /// A fragment for the ticket already exists and `--force` was not given.
    #[error(
        "changelog.d/{file} already exists; edit it, or pass --force to replace it with a fresh skeleton"
    )]
    Exists {
        /// Name of the existing fragment inside changelog.d.
        file: String,
    },
    /// The ULID is not a ticket in the ledger.
    #[error(
        "{ulid} is not a ticket in the ledger; a fragment is named after the ticket that shipped the change"
    )]
    UnknownTicket {
        /// The ULID given.
        ulid: String,
    },
    /// The generated or supplied text would not pass the changelog validator.
    #[error("the fragment text is not valid: {0}; pass a corrected sentence with --sentence")]
    Invalid(FragmentError),
    /// Writing or removing a file failed.
    #[error("changelog.d: {0}")]
    Io(String),
}
