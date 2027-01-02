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

#[cfg(test)]
mod tests {
    use super::*;

    /// Run git in `dir` through the process runner, panicking on failure.
    fn git(dir: &Path, args: &[&str]) {
        let runner = gob_exec::Runner::new(gob_exec::Limits::default());
        let mut full = vec![
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
        ];
        full.extend_from_slice(args);
        let out = gob_git::run_git(&runner, dir, &full, &gob_git::GitOpts::default()).expect("git");
        assert!(out.ok(), "git {args:?}: {}", out.text);
    }

    /// A repo with one commit holding `a.txt` and a second commit that rewrites it.
    fn repo() -> tempfile::TempDir {
        let dir = tempfile::tempdir().expect("tempdir");
        git(dir.path(), &["init", "-q", "-b", "main"]);
        std::fs::write(dir.path().join("a.txt"), "old\n").expect("write");
        git(dir.path(), &["add", "."]);
        git(dir.path(), &["commit", "-q", "-m", "one"]);
        git(dir.path(), &["branch", "base"]);
        std::fs::write(dir.path().join("a.txt"), "new\n").expect("write");
        git(dir.path(), &["commit", "-q", "-am", "two"]);
        dir
    }

    // frob:tests crates/grimble-check/src/clone_alone_base.rs::base_rev
    #[test]
    fn no_base_ref_or_an_unknown_one_gives_no_revision() {
        let dir = repo();
        assert_eq!(base_rev(dir.path(), None), None);
        assert_eq!(base_rev(dir.path(), Some("no-such-ref")), None);
    }

    // frob:tests crates/grimble-check/src/clone_alone_base.rs::base_rev
    // frob:tests crates/grimble-check/src/clone_alone_base.rs::base_reader
    #[test]
    fn the_reader_sees_the_file_as_it_was_at_the_merge_base() {
        let dir = repo();
        let rev = base_rev(dir.path(), Some("base")).expect("merge base");
        let read = base_reader(dir.path(), &rev);
        assert_eq!(read("a.txt").as_deref(), Some("old\n"));
        assert_eq!(read("missing.txt"), None);
    }
}
