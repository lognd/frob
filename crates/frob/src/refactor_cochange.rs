//! `frob refactor list --cochange`: crate pairs that change together in git history, the merge-candidate report of
//! docs/design/shared/refactoring.md (slice R7, root cause C5). It reads `git log --name-only` and writes nothing.

// frob:ticket 01MAJWJCSHH36QXRXWTBYC4X41

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use schemars::JsonSchema;
use serde::Serialize;

/// Smallest co-change percentage listed when `--threshold` is not given.
pub const DEFAULT_THRESHOLD: u32 = 60;
/// Fewest commits a crate must appear in before its pairs are judged (a one-commit crate would always read 100 percent).
const MIN_COMMITS: usize = 3;

/// One crate pair that changes together.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct CoChange {
    /// The first crate (alphabetical).
    pub a: String,
    /// The second crate.
    pub b: String,
    /// Commits touching both.
    pub together: usize,
    /// Commits touching `a`.
    pub a_commits: usize,
    /// Commits touching `b`.
    pub b_commits: usize,
    /// `together` over the commits touching the less-changed crate, as a whole percent.
    pub percent: u32,
}

// frob:ticket 01MAJWJCSHH36QXRXWTBYC4X41
/// The crate a repo-relative path belongs to (`crates/NAME/...`), else none.
fn crate_of(path: &str) -> Option<&str> {
    let rest = path.strip_prefix("crates/")?;
    let (name, tail) = rest.split_once('/')?;
    (!name.is_empty() && !tail.is_empty()).then_some(name)
}

// frob:ticket 01MAJWJCSHH36QXRXWTBYC4X41
/// Pairs of crates co-changing in at least `threshold` percent of the commits of the less-changed one.
///
/// `log` is `git log --name-only --format=%x00` output: commits are separated by a NUL line, paths follow one per
/// line. Crates seen in fewer than three commits are skipped.
pub fn pairs(log: &str, threshold: u32) -> Vec<CoChange> {
    let mut singles: BTreeMap<&str, usize> = BTreeMap::new();
    let mut both: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    for commit in log.split('\0') {
        let crates: BTreeSet<&str> = commit.lines().filter_map(|l| crate_of(l.trim())).collect();
        for c in &crates {
            *singles.entry(c).or_insert(0) += 1;
        }
        for a in &crates {
            for b in
                crates.range::<str, _>((std::ops::Bound::Excluded(*a), std::ops::Bound::Unbounded))
            {
                *both.entry((a, b)).or_insert(0) += 1;
            }
        }
    }
    let mut out: Vec<CoChange> = both
        .into_iter()
        .filter_map(|((a, b), together)| {
            let (na, nb) = (singles[a], singles[b]);
            let low = na.min(nb);
            if low < MIN_COMMITS {
                return None;
            }
            let percent = u32::try_from(together * 100 / low).unwrap_or(100);
            (percent >= threshold).then(|| CoChange {
                a: a.to_owned(),
                b: b.to_owned(),
                together,
                a_commits: na,
                b_commits: nb,
                percent,
            })
        })
        .collect();
    out.sort_by(|x, y| {
        (
            std::cmp::Reverse(x.percent),
            std::cmp::Reverse(x.together),
            &x.a,
            &x.b,
        )
            .cmp(&(
                std::cmp::Reverse(y.percent),
                std::cmp::Reverse(y.together),
                &y.a,
                &y.b,
            ))
    });
    out
}

// frob:ticket 01MAJWJCSHH36QXRXWTBYC4X41
/// The last `commits` non-merge commits of `root` as `git log --name-only` text, or why git could not be read.
///
/// # Errors
///
/// The message when `root` is not a git repository or git fails.
pub fn history(root: &Path, commits: usize) -> Result<String, String> {
    let repo = gob_git::Repo::discover(root).map_err(|e| e.to_string())?;
    let n = format!("-n{commits}");
    let args = [
        "log",
        "--no-merges",
        "--name-only",
        "--format=%x00",
        n.as_str(),
    ];
    let out = repo
        .git(root, &args, &gob_git::GitOpts::default())
        .map_err(|e| e.to_string())?;
    if out.ok() {
        Ok(out.stdout)
    } else {
        Err(out.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn log(commits: &[&[&str]]) -> String {
        let mut out = String::new();
        for c in commits {
            out.push_str("\0\n\n");
            out.push_str(&c.join("\n"));
            out.push('\n');
        }
        out
    }

    // frob:tests crates/frob/src/refactor_cochange.rs::pairs
    #[test]
    fn a_pair_changing_together_is_listed_with_its_percent() {
        let l = log(&[
            &["crates/a/src/x.rs", "crates/b/src/y.rs"],
            &["crates/a/src/x.rs", "crates/b/Cargo.toml"],
            &["crates/a/src/z.rs", "crates/b/src/y.rs", "docs/README.md"],
            &["crates/c/src/c.rs"],
        ]);
        let got = pairs(&l, 60);
        assert_eq!(got.len(), 1, "{got:?}");
        assert_eq!((got[0].a.as_str(), got[0].b.as_str()), ("a", "b"));
        assert_eq!((got[0].together, got[0].percent), (3, 100));
    }

    // frob:tests crates/frob/src/refactor_cochange.rs::pairs
    #[test]
    fn rarely_and_barely_seen_crates_are_not_listed() {
        let l = log(&[
            &["crates/a/src/x.rs", "crates/b/src/y.rs"],
            &["crates/a/src/x.rs"],
            &["crates/a/src/x.rs"],
            &["crates/a/src/x.rs"],
            &["crates/b/src/y.rs"],
            &["crates/b/src/y.rs"],
        ]);
        assert!(pairs(&l, 60).is_empty());
        let one = log(&[&["crates/a/src/x.rs", "crates/b/src/y.rs"]]);
        assert!(pairs(&one, 1).is_empty(), "one commit is not evidence");
    }

    // frob:tests crates/frob/src/refactor_cochange.rs::crate_of
    #[test]
    fn only_paths_inside_a_crate_count() {
        assert_eq!(crate_of("crates/a/src/x.rs"), Some("a"));
        assert_eq!(crate_of("crates/a"), None);
        assert_eq!(crate_of("docs/a/b.md"), None);
    }

    fn git(dir: &Path, args: &[&str]) {
        let mut all = vec![
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.com",
            "-c",
            "commit.gpgsign=false",
        ];
        all.extend_from_slice(args);
        let spec = gob_git::git_spec(dir, &all, std::time::Duration::from_secs(30));
        let out = gob_exec::Runner::new(gob_exec::Limits { jobs: 1 })
            .run(&spec)
            .expect("git runs");
        assert!(
            matches!(out.status, gob_exec::Outcome::Exited(0)),
            "{args:?}: {}",
            out.stderr
        );
    }

    // frob:tests crates/frob/src/refactor_cochange.rs::history
    #[test]
    fn history_lists_the_files_of_the_last_n_commits_only() {
        let dir = tempfile::tempdir().expect("tempdir");
        git(dir.path(), &["init", "-q"]);
        for (n, file) in ["crates/a/old.rs", "crates/b/mid.rs", "crates/c/new.rs"]
            .iter()
            .enumerate()
        {
            let path = dir.path().join(file);
            std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
            std::fs::write(&path, format!("{n}")).expect("write");
            git(dir.path(), &["add", "-A"]);
            git(dir.path(), &["commit", "-q", "-m", &format!("c{n}")]);
        }
        let two = history(dir.path(), 2).expect("history");
        assert!(two.contains("crates/c/new.rs"), "{two:?}");
        assert!(two.contains("crates/b/mid.rs"), "{two:?}");
        assert!(!two.contains("crates/a/old.rs"), "{two:?}");
        assert_eq!(two.matches('\0').count(), 2, "one NUL per commit");
    }

    // frob:tests crates/frob/src/refactor_cochange.rs::history
    #[test]
    fn history_outside_a_git_repository_is_an_error() {
        let dir = tempfile::tempdir().expect("tempdir");
        assert!(history(dir.path(), 5).is_err());
    }
}
