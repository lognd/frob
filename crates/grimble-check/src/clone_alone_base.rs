//! The base side of DUP007: the merge-base commit of the `--base` ref and a reader of files at that commit.
//!
//! The decision lives in `grimble-arch`; this module only touches git.

// frob:ticket 01MB9EG9Y85T2W0C58F1GXEHBK

use std::path::Path;

/// The merge-base commit of `base` and `HEAD` as text, `None` without a base ref or when git cannot say.
// frob:ticket 01MB9EG9Y85T2W0C58F1GXEHBK
pub fn base_rev(root: &Path, base: Option<&str>) -> Option<String> {
    let base = base?;
    let found = gob_git::Repo::discover(root)
        .and_then(|repo| repo.merge_base(base, "HEAD"))
        .map(|oid| oid.map_or_else(|| base.to_owned(), |o| o.to_string()));
    match found {
        Ok(rev) => Some(rev),
        Err(err) => {
            tracing::warn!(%err, base, "cannot resolve the base commit; DUP007 skipped");
            None
        }
    }
}

/// A reader of repo-relative files at commit `rev`: `None` when the file did not exist there or is not text.
// frob:ticket 01MB9EG9Y85T2W0C58F1GXEHBK
pub fn base_reader(root: &Path, rev: &str) -> impl Fn(&str) -> Option<String> {
    let repo = gob_git::Repo::discover(root).ok();
    let rev = rev.to_owned();
    move |path: &str| {
        let bytes = repo.as_ref()?.read_blob_at(&rev, path).ok()??;
        String::from_utf8(bytes).ok()
    }
}
