//! How a commit names a ticket: `Frob-Ticket:` trailers, `ticket <ULID>` or `~<ULID>` in a message, and `changelog.d/<ULID>.<kind>.md` fragments (shared with `frob-land`, which scans history with it).

/// Length of a ULID.
const ULID_LEN: usize = 26;

/// Whether `c` is a Crockford base32 digit as ULIDs use (uppercase, no I L O U).
fn is_ulid_char(c: char) -> bool {
    c.is_ascii_digit() || (c.is_ascii_uppercase() && !matches!(c, 'I' | 'L' | 'O' | 'U'))
}

/// Whether `word` is a whole ULID.
fn is_ulid(word: &str) -> bool {
    word.len() == ULID_LEN && word.chars().all(is_ulid_char)
}

// frob:ticket 01MA2P3J5F357YRGMZ9638TWC6
/// The ticket ids a commit message names: after `ticket ` (any case, so `Frob-Ticket:` and `(ticket ID)` match), after `~`, or in a comma list continuing one of those.
#[must_use]
pub fn ids_in_message(message: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut prev_word = "";
    let mut chained = false;
    let mut rest = message;
    while !rest.is_empty() {
        let start = rest
            .find(|c: char| c.is_ascii_alphanumeric())
            .unwrap_or(rest.len());
        let sep = &rest[..start];
        let tail = &rest[start..];
        let end = tail
            .find(|c: char| !c.is_ascii_alphanumeric())
            .unwrap_or(tail.len());
        let word = &tail[..end];
        let list_item = chained && sep.trim() == ",";
        let named = prev_word.eq_ignore_ascii_case("ticket") || sep.ends_with('~');
        chained = is_ulid(word) && (named || list_item);
        if chained {
            found.push(word.to_owned());
        }
        prev_word = word;
        rest = &tail[end..];
    }
    found
}

// frob:ticket 01MA2P3J5F357YRGMZ9638TWC6
/// The ticket id of a `changelog.d/<ULID>.<kind>.md` path, when it is one.
#[must_use]
pub fn fragment_id(path: &str) -> Option<String> {
    let name = path.trim().strip_prefix("changelog.d/")?;
    let stem = name.split('.').next()?;
    is_ulid(stem).then(|| stem.to_owned())
}
