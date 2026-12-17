//! Tickets a landed commit names: `Frob-Ticket:` trailers, `ticket <ULID>` or `~<ULID>` in the message, and `changelog.d/<ULID>.<kind>.md` fragments the commit added.
//!
//! Builders land by hand, so the commit history is the only record that a
//! ticket's work reached the base. [`scan`] reads the whole history of a ref
//! (no window: a done ticket is skipped by the caller, so rescans are cheap to
//! act on) and maps each named ticket id to the newest commit naming it.

use std::collections::BTreeMap;

use crate::error::LandError;
use crate::git::git;

/// Record separator between commits in the `git log` output.
const RECORD_SEP: char = '\u{1e}';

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

/// Map each id of `out` (newest first) to its first commit.
fn note(out: &mut BTreeMap<String, String>, sha: &str, ids: Vec<String>) {
    for id in ids {
        out.entry(id).or_insert_with(|| sha.to_owned());
    }
}

/// Run `git log` on `base_ref` with `args` and return its stdout.
fn log(repo: &gob_git::Repo, base_ref: &str, args: &[&str]) -> Result<String, LandError> {
    let mut full = vec!["log", "--no-color", "--no-ext-diff", "--no-renames"];
    full.extend_from_slice(args);
    full.push(base_ref);
    let run = git(
        repo,
        repo.work_dir().unwrap_or_else(|| repo.common_dir()),
        &full,
    )?;
    if !run.ok() {
        return Err(LandError::Config(format!(
            "git log {base_ref} failed: {}",
            run.text
        )));
    }
    Ok(run.stdout)
}

// frob:ticket 01MA2P3J5F357YRGMZ9638TWC6
/// Ticket id to the newest commit of `base_ref` that names it by message or by an added fragment.
///
/// # Errors
///
/// Git failures.
pub fn scan(repo: &gob_git::Repo, base_ref: &str) -> Result<BTreeMap<String, String>, LandError> {
    let mut out = BTreeMap::new();
    let messages = log(repo, base_ref, &["--format=%x1e%H%n%B"])?;
    for record in messages.split(RECORD_SEP) {
        if let Some((sha, body)) = record.split_once('\n') {
            note(&mut out, sha.trim(), ids_in_message(body));
        }
    }
    let added = log(
        repo,
        base_ref,
        &[
            "--diff-filter=A",
            "--name-only",
            "--format=%x1e%H",
            "--",
            "changelog.d",
        ],
    )?;
    for record in added.split(RECORD_SEP) {
        let mut lines = record.lines();
        let Some(sha) = lines.next().map(str::trim).filter(|s| !s.is_empty()) else {
            continue;
        };
        note(&mut out, sha, lines.filter_map(fragment_id).collect());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: &str = "01MA2P3J5F357YRGMZ9638TWC6";
    const B: &str = "01MA2P3JPFHZCPJAKQJZRKTPH7";

    // frob:tests ids_in_message
    #[test]
    fn subject_trailer_and_tilde_ids_are_found_and_bare_ulids_are_not() {
        assert_eq!(ids_in_message(&format!("fix x (ticket {A})")), [A]);
        assert_eq!(
            ids_in_message(&format!("squash\n\nFrob-Ticket: {A}, {B}")),
            [A, B]
        );
        assert_eq!(ids_in_message(&format!("see ~{B} too")), [B]);
        assert!(ids_in_message(&format!("random {A} mention")).is_empty());
        assert!(ids_in_message("ticket 123").is_empty());
    }

    // frob:tests fragment_id
    #[test]
    fn only_fragment_paths_with_a_ulid_stem_name_a_ticket() {
        assert_eq!(
            fragment_id(&format!("changelog.d/{A}.fixed.md")).as_deref(),
            Some(A)
        );
        assert_eq!(fragment_id("changelog.d/README.md"), None);
        assert_eq!(fragment_id(&format!("docs/{A}.md")), None);
    }
}
