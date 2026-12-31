//! Find paths moved by hand that still carry pins (REFAC001), cheaply from git's own diff.

use std::path::Path;
use std::time::Duration;

use gob_directives::DirectiveRecord;
use gob_rules::HandMove;

use crate::hand_moves_pair::{Changes, Moved, collapse, pair, parse_name_status};

// frob:ticket 01MADZ3SHRASDMFHKCJHR1CP8Y

/// Largest file whose content is compared; a bigger one is not paired.
const MAX_FILE: u64 = 256 * 1024;
/// Most deleted or added files compared; the pairing is quadratic.
const MAX_SIDE: usize = 300;

/// The pins a path carries: lock rows, lock doc targets and directive tokens that name it.
pub(crate) struct PinSources<'a> {
    /// `frob.lock` symbol keys and doc targets, as written.
    pub lock_keys: Vec<&'a str>,
    /// Every directive token with the file it was written in.
    pub directives: Vec<(&'a str, &'a str)>,
}

/// The path part of a pin: a symref `path::name`, a target `path#slug`, or a bare path.
fn pin_path(pin: &str) -> &str {
    pin.split(['#', ':']).next().unwrap_or(pin)
}

/// How many pins name `from` or something under it; a directive inside `from` itself does not count.
// frob:ticket 01MADZ3SHRASDMFHKCJHR1CP8Y
pub(crate) fn count_pins(from: &str, sources: &PinSources<'_>) -> usize {
    let under = |p: &str| p == from || p.strip_prefix(from).is_some_and(|r| r.starts_with('/'));
    let lock = sources
        .lock_keys
        .iter()
        .filter(|k| under(pin_path(k)))
        .count();
    let directives = sources
        .directives
        .iter()
        .filter(|(file, token)| !under(file) && under(pin_path(token)))
        .count();
    lock + directives
}

/// Run `git` in `root` and return stdout, `None` when it fails.
fn git_out(repo: &gob_git::Repo, root: &Path, args: &[&str]) -> Option<String> {
    let opts = gob_git::GitOpts::with_timeout(Duration::from_secs(20));
    let out = repo.git(root, args, &opts).ok()?;
    (out.code == 0).then_some(out.stdout)
}

/// Deleted and added files since `base_ref` (or `HEAD` when it does not resolve), untracked files counted as added.
// frob:ticket 01MADZ3SHRASDMFHKCJHR1CP8Y
fn changes(repo: &gob_git::Repo, root: &Path, base_ref: &str) -> Changes {
    let diff = |rev: &str| git_out(repo, root, &["diff", "-M", "--name-status", "-z", rev]);
    let mut found = diff(base_ref)
        .or_else(|| diff("HEAD"))
        .map(|out| parse_name_status(&out))
        .unwrap_or_default();
    if let Some(out) = git_out(repo, root, &["ls-files", "-o", "--exclude-standard", "-z"]) {
        found
            .added
            .extend(out.split('\0').filter(|p| !p.is_empty()).map(str::to_owned));
    }
    found
}

/// The base-ref bytes of each deleted file, skipping those too big or unreadable.
fn deleted_content(repo: &gob_git::Repo, rev: &str, paths: &[String]) -> Vec<(String, Vec<u8>)> {
    paths
        .iter()
        .filter_map(|p| {
            let bytes = repo.read_blob_at_capped(rev, p, MAX_FILE).ok().flatten()?;
            Some((p.clone(), bytes))
        })
        .collect()
}

/// The working-tree bytes of each added file, skipping those too big or unreadable.
fn added_content(root: &Path, paths: &[String]) -> Vec<(String, Vec<u8>)> {
    paths
        .iter()
        .filter_map(|p| {
            let bytes = gob_fs::read_regular_capped_bytes(&root.join(p), MAX_FILE)
                .ok()
                .flatten()?;
            Some((p.clone(), bytes))
        })
        .collect()
}

/// Every deleted-to-added pair: those matched by content, then the renames git detected itself.
// frob:ticket 01MB6RH3F58HZZECPKMS30YMZY
fn moved_pairs(
    repo: &gob_git::Repo,
    root: &Path,
    base_ref: &str,
    found: &Changes,
) -> Vec<crate::hand_moves_pair::Pair> {
    let rev = if repo.rev_parse(base_ref).is_ok() {
        base_ref
    } else {
        "HEAD"
    };
    let old = deleted_content(repo, rev, &found.deleted);
    let new = added_content(root, &found.added);
    let mut pairs = pair(&old, &new);
    pairs.extend(
        found
            .renamed
            .iter()
            .map(|(from, to, pure)| crate::hand_moves_pair::Pair {
                from: from.clone(),
                to: to.clone(),
                pure: *pure,
            }),
    );
    pairs
}

/// Hand-made moves since `base_ref` whose old path still carries pins, in path order.
// frob:ticket 01MADZ3SHRASDMFHKCJHR1CP8Y
pub(crate) fn detect(root: &Path, base_ref: &str, sources: &PinSources<'_>) -> Vec<HandMove> {
    let Ok(repo) = gob_git::Repo::discover_shared(root) else {
        return Vec::new();
    };
    let found = changes(&repo, root, base_ref);
    if found.deleted.len() > MAX_SIDE || found.added.len() > MAX_SIDE {
        tracing::debug!(
            deleted = found.deleted.len(),
            added = found.added.len(),
            "REFAC001 skipped a very large change"
        );
        return Vec::new();
    }
    let pairs = moved_pairs(&repo, root, base_ref, &found);
    let mut gone = found.deleted;
    gone.extend(found.renamed.iter().map(|(from, _, _)| from.clone()));
    collapse(&pairs, &gone)
        .into_iter()
        .filter_map(|m| with_pins(m, sources))
        .collect()
}

/// The move as a finding fact, `None` when nothing pins the old path.
fn with_pins(m: Moved, sources: &PinSources<'_>) -> Option<HandMove> {
    let pins = count_pins(&m.from, sources);
    (pins > 0).then_some(HandMove {
        from: m.from,
        to: m.to,
        pure: m.pure,
        pins,
        files: m.files,
    })
}

/// Everything in the directive records that can name a path, with the file it was written in.
pub(crate) fn directive_tokens<'a>(
    directives: &'a [DirectiveRecord],
    path_of: &dyn Fn(&DirectiveRecord) -> Option<&'a str>,
) -> Vec<(&'a str, &'a str)> {
    directives
        .iter()
        .filter_map(|d| path_of(d).map(|file| (d, file)))
        .flat_map(|(d, file)| {
            d.args
                .positional
                .iter()
                .map(move |t| (file, t.value.as_str()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/frob-check/src/hand_moves.rs::count_pins
    #[test]
    fn pins_count_lock_rows_and_outside_directives_but_not_the_moved_file_itself() {
        let sources = PinSources {
            lock_keys: vec![
                "src/old.rs::greet",
                "src/oldish.rs::x",
                "src/old/a.rs::y",
                "docs/g.md#top",
            ],
            directives: vec![
                ("docs/g.md", "src/old.rs#intro"),
                ("src/old.rs", "src/old.rs::self"),
            ],
        };
        assert_eq!(count_pins("src/old.rs", &sources), 2);
        assert_eq!(count_pins("src/old", &sources), 1);
        assert_eq!(count_pins("src/none.rs", &sources), 0);
    }
}
