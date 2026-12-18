//! Everyone who authored or committed the files under review.

// frob:ticket 01MA5JVHJQ807ZJ4Y8KKPKAMBM

use std::collections::BTreeSet;
use std::path::Path;

use gob_git::{GitOpts, Repo, run_git};
use gob_lock::{ReviewRefusal, identity_tokens, trailer_tokens};

fn git(repo: &Repo, root: &Path, args: &[&str]) -> Result<String, ReviewRefusal> {
    let out = run_git(repo.runner(), root, args, &GitOpts::default())
        .map_err(|_| ReviewRefusal::author_unknown(format!("git {} failed", args.join(" "))))?;
    if out.ok() {
        Ok(out.stdout)
    } else {
        Err(ReviewRefusal::author_unknown(format!(
            "git {} failed",
            args.join(" ")
        )))
    }
}

/// Everyone who authored or committed `files` (root-relative), and whoever runs the command, as
/// lowercase identifiers: author and committer names, addresses and local parts, and the parties
/// named by author trailers.
///
/// # Errors
///
/// `E-REVIEW-AUTHOR-UNKNOWN` when `root` is not a git checkout, a file has uncommitted changes, has
/// no history, or git fails: an author that cannot be shown is treated as the reviewer.
pub fn authors_of(
    root: &Path,
    files: &BTreeSet<String>,
) -> Result<BTreeSet<String>, ReviewRefusal> {
    let repo = Repo::discover(root).map_err(|_| {
        ReviewRefusal::author_unknown(
            "the repository is not a git checkout, so the author of the change is unknown",
        )
    })?;
    let mut out = BTreeSet::new();
    for f in files {
        if !git(&repo, root, &["status", "--porcelain", "--", f])?
            .trim()
            .is_empty()
        {
            return Err(ReviewRefusal::author_unknown(format!(
                "`{f}` has uncommitted changes, so its author is not yet recorded"
            )));
        }
        let log = git(
            &repo,
            root,
            &[
                "log",
                "--format=%an%x1f%ae%x1f%cn%x1f%ce%x1f%B%x1e",
                "--",
                f,
            ],
        )?;
        let mut any = false;
        for rec in log.split('\u{1e}').filter(|r| !r.trim().is_empty()) {
            any = true;
            let mut parts = rec.splitn(5, '\u{1f}');
            let mut next = || parts.next().unwrap_or_default();
            let (an, ae, cn, ce) = (next(), next(), next(), next());
            identity_tokens(an, ae, &mut out);
            identity_tokens(cn, ce, &mut out);
            trailer_tokens(next(), &mut out);
        }
        if !any {
            return Err(ReviewRefusal::author_unknown(format!(
                "`{f}` has no commit, so its author is unknown"
            )));
        }
    }
    if let Some((n, e)) = repo.config_user() {
        identity_tokens(&n, &e, &mut out);
    }
    Ok(out)
}
