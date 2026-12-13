//! Narrowing a broad lease to the paths its holder has actually changed (frob:ticket 01M9PM41DTGNX91BY3VRW11TDQ).
//!
//! A directory-wide lease such as `docs/spec_review/**` reserves a whole subtree, so one idle
//! holder would stop every other ticket from touching files the holder never edits. When another
//! ticket asks for a lease, a widen or a landing, a wildcard entry of the holder's scope therefore
//! contends only for the files that the holder's branch differs on (committed or not). A literal
//! entry stays a reservation, and a holder whose changes cannot be read keeps its whole glob.

use std::collections::BTreeSet;
use std::path::Path;

use gob_git::{Repo, TreeRef};

use crate::model::Lease;
use crate::overlap::{ScopeMatcher, has_wildcard, normalize};
use crate::widen::{literal_glob, split_entries};

/// The base a holder's diff is taken against when its lease pinned none.
const DEFAULT_BASE: &str = "main";

/// Reads the paths the holder of a lease has changed, or `None` when that cannot be known.
pub type ChangeReader = dyn Fn(&Lease) -> Option<BTreeSet<String>> + Send + Sync;

/// The paths changed in `worktree` since it left `base` (merge-base semantics), uncommitted and untracked included.
///
/// `None` when the worktree is not a repository or the diff fails: the caller must then assume the worst.
// frob:ticket 01M9PM41DTGNX91BY3VRW11TDQ
pub fn changed_paths_in(worktree: &Path, base: Option<&str>) -> Option<BTreeSet<String>> {
    let repo = Repo::discover(worktree).ok()?;
    let base = base.unwrap_or(DEFAULT_BASE);
    let from = match repo.merge_base(base, "HEAD") {
        Ok(Some(mb)) => TreeRef::Oid(mb),
        Ok(None) => TreeRef::Ref(base.to_owned()),
        Err(e) => {
            tracing::debug!(base, error = %e, "holder diff base unresolved; the lease stays whole");
            return None;
        }
    };
    match repo.diff_names(&from, &TreeRef::WorkTree) {
        Ok(paths) => Some(paths.into_iter().map(|c| c.path).collect()),
        Err(e) => {
            tracing::debug!(error = %e, "holder diff failed; the lease stays whole");
            None
        }
    }
}

/// The default [`ChangeReader`]: the diff of the lease holder's own worktree against the lease's pinned base.
// frob:ticket 01M9PM41DTGNX91BY3VRW11TDQ
pub fn holder_changes(lease: &Lease) -> Option<BTreeSet<String>> {
    changed_paths_in(&lease.holder.worktree, lease.base.as_deref())
}

/// The scope `lease` contends with: literal entries as they are, and each wildcard entry cut down to the `changed` paths it matches.
///
/// `None` for `changed` keeps the scope whole.
// frob:ticket 01M9PM41DTGNX91BY3VRW11TDQ
pub fn narrowed_scope(scope: &[String], changed: Option<&BTreeSet<String>>) -> Vec<String> {
    let Some(changed) = changed else {
        return scope.to_vec();
    };
    let mut out: Vec<String> = Vec::new();
    for entry in scope.iter().flat_map(|e| split_entries(e)) {
        let norm = normalize(&entry);
        if !has_wildcard(&norm) {
            out.push(entry);
            continue;
        }
        let Ok(m) = ScopeMatcher::new(&norm) else {
            // An entry that does not parse is kept whole so the caller reports it.
            out.push(entry);
            continue;
        };
        out.extend(
            changed
                .iter()
                .filter(|p| m.is_match(p))
                .map(|p| literal_glob(p)),
        );
    }
    out.sort();
    out.dedup();
    out
}

/// `lease` with its scope narrowed by `read` (see [`narrowed_scope`]); the lease is unchanged when it has no wildcard entry.
// frob:ticket 01M9PM41DTGNX91BY3VRW11TDQ
pub fn narrowed_lease(lease: &Lease, read: &ChangeReader) -> Lease {
    if !lease
        .scope
        .iter()
        .any(|e| split_entries(e).iter().any(|g| has_wildcard(&normalize(g))))
    {
        return lease.clone();
    }
    let changed = read(lease);
    let scope = narrowed_scope(&lease.scope, changed.as_ref());
    tracing::debug!(
        ticket = %lease.ticket,
        from = lease.scope.len(),
        to = scope.len(),
        known = changed.is_some(),
        "holder scope narrowed to its changes"
    );
    Lease {
        scope,
        ..lease.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(paths: &[&str]) -> BTreeSet<String> {
        paths.iter().map(|s| (*s).to_owned()).collect()
    }

    fn scope(globs: &[&str]) -> Vec<String> {
        globs.iter().map(|s| (*s).to_owned()).collect()
    }

    // frob:ticket 01M9PM41DTGNX91BY3VRW11TDQ
    // frob:tests crates/frob-lease/src/changes.rs::narrowed_scope
    #[test]
    fn a_wildcard_entry_is_cut_down_to_the_changed_paths_it_matches() {
        let got = narrowed_scope(
            &scope(&["docs/**", "src/a.rs"]),
            Some(&set(&["docs/x.md", "src/other.rs"])),
        );
        assert_eq!(got, scope(&["docs/x.md", "src/a.rs"]));
    }

    // frob:ticket 01M9PM41DTGNX91BY3VRW11TDQ
    // frob:tests crates/frob-lease/src/changes.rs::narrowed_scope
    #[test]
    fn unknown_changes_keep_the_scope_whole() {
        let whole = scope(&["docs/**"]);
        assert_eq!(narrowed_scope(&whole, None), whole);
    }

    // frob:ticket 01M9PM41DTGNX91BY3VRW11TDQ
    // frob:tests crates/frob-lease/src/changes.rs::changed_paths_in
    #[test]
    fn a_directory_that_is_no_repository_has_unknown_changes() {
        let dir = tempfile::tempdir().expect("tempdir");
        assert_eq!(changed_paths_in(&dir.path().join("nope"), None), None);
    }
}
