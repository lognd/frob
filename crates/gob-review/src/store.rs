//! The verdict store: each stored verdict document is a file named by its own digest, committed
//! beside the lock, so a row's `verdict` can be checked by hashing what it names.

// frob:ticket 01MA5KJZNKWY8V79RNCWAAFRKG

/// The directory (repo-relative) holding verdict documents.
pub const DIR: &str = "frob.reviews";

/// The digest of a verdict document (blake3 hex of its exact bytes).
#[must_use]
pub fn digest(document: &str) -> String {
    blake3::hash(document.as_bytes()).to_hex().to_string()
}

/// Where the document with this digest lives, repo-relative.
#[must_use]
pub fn rel_path(digest: &str) -> String {
    format!("{DIR}/{digest}.json")
}
