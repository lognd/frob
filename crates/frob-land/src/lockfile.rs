//! Resolving a base-merge conflict confined to generated files (frob:ticket 01M418TM2GZ24YPQE7ECTKE1J4, frob:ticket 01M51CKG5T7817RJXJ57H020EB).
//!
//! Generated outputs (`[lease] generated_files`, the `gen all` pages and
//! schemas) are resolved the same way: take the base side, then re-run
//! `cargo dev gen all` on the merged tree and commit what it writes.
//!
//! A lockfile is generated, so a textual conflict in it carries no intent:
//! take the base side (`git checkout --theirs`, the base is the branch being
//! merged in) and let the ecosystem's offline resolver re-add what the ticket's
//! manifest changes need. Only Cargo has a resolver today; any other lockfile
//! refuses with a remedy. The resolver is `cargo metadata --offline`: it
//! reconciles `Cargo.lock` with the manifests keeping every locked version it
//! can, while `cargo update --workspace --offline` re-resolves workspace
//! members and rewrites more of the file.

use gob_path::Shown;
use std::path::Path;

use frob_lease::LeaseConfig;
use frob_lease::overlap::glob_set;
use gob_git::Repo;

use crate::error::{LandError, needs_action};
use crate::git::{cargo, git};

/// Stable code of the refusal when a lockfile conflict cannot be regenerated.
const CODE_LOCKFILE: &str = "E-LAND-LOCKFILE";

/// Stable code of the refusal when a generated-file conflict cannot be regenerated.
const CODE_GENERATED: &str = "E-LAND-GENERATED";

/// The `[lease]` globs whose conflicts land resolves by regeneration.
#[derive(Debug, Clone, Default)]
pub(crate) struct Regenerable {
    /// `shared_files`: lockfiles an offline resolver rebuilds.
    pub shared: Vec<String>,
    /// `generated_files`: outputs `cargo dev gen all` rewrites.
    pub generated: Vec<String>,
}

/// The `[lease] shared_files` and `generated_files` globs committed at `base`, read before any merge starts (frob:ticket 01M43FX5KWVP277RX5666MMPM1).
///
/// Land never reads configuration from the worktree while a merge may be in
/// progress: its `frob.toml` can hold conflict markers. The base is the
/// authority land merges toward, so its committed file decides.
pub(crate) fn committed_regenerable(wt: &Repo, base: &str) -> Result<Regenerable, LandError> {
    let label = Path::new("frob.toml");
    let text = match wt.read_blob_at_capped(base, "frob.toml", gob_fs::MAX_CONFIG_BYTES)? {
        Some(bytes) => String::from_utf8(bytes)
            .map_err(|e| LandError::Config(format!("{base}:frob.toml is not UTF-8: {e}")))?,
        None => String::new(),
    };
    let cfg = gob_config::load_str::<LeaseConfig>(&text, label)
        .map_err(|e| LandError::Config(format!("{base}:frob.toml: {e}")))?;
    Ok(Regenerable {
        shared: cfg.value.shared_files,
        generated: cfg.value.generated_files,
    })
}

/// True when every conflicted path is a shared lockfile or a generated output.
pub(crate) fn all_regenerable(globs: &Regenerable, paths: &[String]) -> Result<bool, LandError> {
    if paths.is_empty() {
        return Ok(false);
    }
    let shared = glob_set(&globs.shared).map_err(|e| LandError::Config(e.to_string()))?;
    let generated = glob_set(&globs.generated).map_err(|e| LandError::Config(e.to_string()))?;
    Ok(paths
        .iter()
        .all(|p| shared.is_match(p) || generated.is_match(p)))
}

/// Resolve the in-progress merge whose only conflicts are the lockfiles and generated outputs `paths`, then commit it.
// frob:ticket 01M50C2K3H0STZWFR5P29BWY8G
///
/// The merge is aborted and a refusal returned when a lockfile has no offline
/// resolver or the resolver fails; any other error (a spawn failure, a bad
/// glob) aborts the merge too, so a failed resolve never leaves one in progress.
pub(crate) fn resolve(
    wt: &Repo,
    wt_path: &Path,
    base: &str,
    globs: &Regenerable,
    paths: &[String],
) -> Result<String, LandError> {
    let out = resolve_steps(wt, wt_path, base, globs, paths);
    if out.is_err() {
        abort_merge(wt, wt_path);
    }
    out
}

/// Abort the merge in progress at `wt_path`; the outcome is logged, never raised, so the original error stays the one reported.
fn abort_merge(wt: &Repo, wt_path: &Path) {
    match git(wt, wt_path, &["merge", "--abort"]) {
        Ok(run) => tracing::warn!(aborted = run.ok(), "lockfile conflict unresolved"),
        Err(e) => tracing::error!(error = %e, "merge abort failed"),
    }
}

// frob:ticket 01M93FZ0NYK1PKZHAJZGJ4Y5FT
/// The resolution steps of [`resolve`]; the caller aborts the merge when this fails.
fn resolve_steps(
    wt: &Repo,
    wt_path: &Path,
    base: &str,
    globs: &Regenerable,
    paths: &[String],
) -> Result<String, LandError> {
    let generated = glob_set(&globs.generated).map_err(|e| LandError::Config(e.to_string()))?;
    let (generated_paths, paths): (Vec<String>, Vec<String>) =
        paths.iter().cloned().partition(|p| generated.is_match(p));
    let paths = paths.as_slice();
    let refuse =
        |why: String, remedy: String| -> LandError { needs_action(CODE_LOCKFILE, why, remedy) };
    for path in paths {
        if file_name(path) != "Cargo.lock" {
            return Err(refuse(
                format!("merging {base} conflicts in {path}, a lockfile with no offline resolver"),
                format!(
                    "git -C {} merge {base}, regenerate {path} with your package manager, commit, then frob land again",
                    Shown::of(wt_path)
                ),
            ));
        }
    }
    for path in paths {
        let taken = git(wt, wt_path, &["checkout", "--theirs", "--", path])?;
        if !taken.ok() {
            return Err(refuse(
                format!("taking the {base} side of {path} failed: {}", taken.text),
                format!(
                    "git -C {} merge {base} and resolve by hand",
                    Shown::of(wt_path)
                ),
            ));
        }
        let dir = wt_path.join(Path::new(path).parent().unwrap_or_else(|| Path::new("")));
        let regen = cargo(
            wt,
            &dir,
            &["metadata", "--offline", "--format-version", "1"],
        )?;
        tracing::info!(path, ok = regen.ok(), "Cargo.lock regenerated offline");
        if !regen.ok() {
            return Err(refuse(
                format!(
                    "regenerating {path} with `cargo metadata --offline` failed: {}",
                    regen.text
                ),
                format!(
                    "git -C {} merge {base}, run cargo update in the failing crate, commit, then frob land again",
                    Shown::of(wt_path)
                ),
            ));
        }
        stage_lockfile(wt, wt_path, base, path)?;
    }
    if !generated_paths.is_empty() {
        regenerate(wt, wt_path, base, globs, &generated_paths)?;
    }
    // Explicit identity so the merge commit never depends on ambient git config (CI has none).
    let commit = git(
        wt,
        wt_path,
        &[
            "-c",
            "user.name=frob-land",
            "-c",
            "user.email=frob-land@localhost",
            "commit",
            "--no-edit",
        ],
    )?;
    if !commit.ok() {
        return Err(refuse(
            format!("committing the lockfile merge failed: {}", commit.text),
            format!(
                "git -C {} merge {base} and resolve by hand",
                Shown::of(wt_path)
            ),
        ));
    }
    tracing::info!(
        lockfiles = paths.len(),
        generated = generated_paths.len(),
        "conflicts resolved by regeneration"
    );
    Ok("merged (lockfile regenerated)".to_owned())
}

// frob:ticket 01M93FZ0NYK1PKZHAJZGJ4Y5FT
/// Stage the regenerated lockfile `path`; a failed `git add` refuses, so the merge is never committed with the conflict still unmerged.
fn stage_lockfile(wt: &Repo, wt_path: &Path, base: &str, path: &str) -> Result<(), LandError> {
    let added = git(wt, wt_path, &["add", "--", path])?;
    if added.ok() {
        return Ok(());
    }
    Err(needs_action(
        CODE_LOCKFILE,
        format!("staging the regenerated {path} failed: {}", added.text),
        format!(
            "git -C {} merge {base} and resolve by hand",
            Shown::of(wt_path)
        ),
    ))
}

/// Take the base side of each generated conflict, re-run `cargo dev gen all` on the merged tree and stage what it wrote.
fn regenerate(
    wt: &Repo,
    wt_path: &Path,
    base: &str,
    globs: &Regenerable,
    generated_paths: &[String],
) -> Result<(), LandError> {
    let by_hand = format!(
        "git -C {} merge {base}, run `cargo dev gen all`, commit, then frob land again",
        Shown::of(wt_path)
    );
    for path in generated_paths {
        let taken = git(wt, wt_path, &["checkout", "--theirs", "--", path])?;
        if !taken.ok() {
            return Err(needs_action(
                CODE_GENERATED,
                format!("taking the {base} side of {path} failed: {}", taken.text),
                by_hand,
            ));
        }
    }
    let regen = cargo(wt, wt_path, &["dev", "gen", "all"])?;
    tracing::info!(
        ok = regen.ok(),
        "generated files regenerated on the merged tree"
    );
    if !regen.ok() {
        return Err(needs_action(
            CODE_GENERATED,
            format!(
                "`cargo dev gen all` on the merged tree failed: {}",
                regen.text
            ),
            by_hand,
        ));
    }
    for glob in &globs.generated {
        let spec = format!(":(glob){glob}");
        let add = git(wt, wt_path, &["add", "-A", "--", &spec])?;
        if !add.ok() {
            return Err(needs_action(
                CODE_GENERATED,
                format!("staging {glob} failed: {}", add.text),
                by_hand,
            ));
        }
    }
    Ok(())
}

fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Run git in `dir`, requiring success.
    fn git_ok(repo: &Repo, dir: &Path, args: &[&str]) {
        let run = git(repo, dir, args).expect("spawn git");
        assert!(run.ok(), "git {args:?}: {}", run.text);
    }

    /// Commit `body` as `f.txt` on the current branch of `dir`.
    fn commit_f(repo: &Repo, dir: &Path, body: &str) {
        std::fs::write(dir.join("f.txt"), body).expect("write");
        git_ok(repo, dir, &["add", "f.txt"]);
        git_ok(repo, dir, &["commit", "-q", "-m", body]);
    }

    /// A repo whose `main` is mid-merge of `other` with `f.txt` conflicted.
    fn merging_repo() -> (tempfile::TempDir, Repo) {
        let tmp = tempfile::tempdir().expect("tempdir");
        let dir = tmp.path();
        let repo = Repo::init(dir).expect("init");
        git_ok(&repo, dir, &["symbolic-ref", "HEAD", "refs/heads/main"]);
        git_ok(&repo, dir, &["config", "user.name", "T"]);
        git_ok(&repo, dir, &["config", "user.email", "t@example.com"]);
        commit_f(
            &repo, dir, "root
",
        );
        git_ok(&repo, dir, &["branch", "other"]);
        commit_f(
            &repo,
            dir,
            "main side
",
        );
        git_ok(&repo, dir, &["checkout", "-q", "other"]);
        commit_f(
            &repo,
            dir,
            "other side
",
        );
        git_ok(&repo, dir, &["checkout", "-q", "main"]);
        let merged = git(&repo, dir, &["merge", "other"]).expect("spawn git");
        assert!(!merged.ok(), "the fixture merge must conflict");
        (tmp, repo)
    }

    // frob:tests crates/frob-land/src/lockfile.rs::resolve
    #[test]
    fn an_error_before_any_step_still_aborts_the_merge() {
        let (tmp, repo) = merging_repo();
        assert!(repo.git_dir().join("MERGE_HEAD").exists());
        let globs = Regenerable {
            shared: Vec::new(),
            generated: vec!["[".to_owned()],
        };
        let err = resolve(&repo, tmp.path(), "other", &globs, &["f.txt".to_owned()])
            .expect_err("a bad glob is an error");
        assert!(matches!(err, LandError::Config(_)), "{err}");
        assert!(
            !repo.git_dir().join("MERGE_HEAD").exists(),
            "no merge is left in progress"
        );
    }

    // frob:ticket 01M93FZ0NYK1PKZHAJZGJ4Y5FT
    // frob:tests crates/frob-land/src/lockfile.rs::stage_lockfile
    #[test]
    fn a_failed_git_add_of_the_lockfile_is_refused() {
        let (tmp, repo) = merging_repo();
        let err = stage_lockfile(&repo, tmp.path(), "other", "missing/Cargo.lock")
            .expect_err("nothing to stage");
        assert!(err.to_string().contains("staging the regenerated"), "{err}");
    }

    // frob:tests crates/frob-land/src/lockfile.rs::resolve
    #[test]
    fn a_lockfile_without_a_resolver_aborts_the_merge() {
        let (tmp, repo) = merging_repo();
        let globs = Regenerable::default();
        let err = resolve(&repo, tmp.path(), "other", &globs, &["f.txt".to_owned()])
            .expect_err("no resolver");
        assert!(err.to_string().contains("no offline resolver"), "{err}");
        assert!(!repo.git_dir().join("MERGE_HEAD").exists());
    }
}
