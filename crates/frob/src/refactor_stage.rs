//! The effects of `frob refactor move` slice R3: read the moved tree, verify the move was pure, and stage the lock
//! and baseline rewrites as `gob_fs::Edit`s for the shared all-or-nothing writer. Decisions live in `refactor_rekey`.

// frob:ticket 01MAE6WB9Q2NH6E6AWH8634YZV
// frob:ticket 01MAECVN1QC1N2DKZFSMVVVAMW

use std::path::Path;

use frob_ack::Inputs;
use gob_cli::Context;
use gob_lock::LockFile;
use gob_rules::{Baseline, baseline_file_name};

use crate::refactor_carry::{Carry, approval_digests, grimble_path, rekeyed_approvals};
use crate::refactor_move::replace_path;
use crate::refactor_rekey::{
    BaselineMove, LockPlan, Moved, baseline_moves, digest_changes, live_subjects, lock_path,
    new_keys, probe, rekeyed_baseline, rekeyed_lock,
};
use crate::refactor_target::Target;

/// Why the rekeys could not be staged.
#[derive(Debug)]
pub enum StageError {
    /// Rows whose digests the move would change (`old -> new`); never rewritten.
    Digest(Vec<String>),
    /// Anything else, as text.
    Other(String),
}

/// Everything the second commit writes, and what became of each baseline key.
#[derive(Debug, Default)]
pub struct Staged {
    /// The lock and baseline rewrites.
    pub edits: Vec<gob_fs::Edit>,
    /// One entry per baseline key that names the moved path.
    pub baseline: Vec<BaselineMove>,
}

/// What a staging run reads.
pub struct Job<'a> {
    /// The repository root.
    pub root: &'a Path,
    /// The moved target (its old path).
    pub target: &'a Target,
    /// The new path.
    pub to: &'a str,
    /// The carried lock, `grimble.lock` and approval keys, with the digests of their old keys.
    pub carry: &'a Carry,
}

/// Wrap an error as [`StageError::Other`].
fn other(e: impl std::fmt::Display) -> StageError {
    StageError::Other(e.to_string())
}

/// `Name <email>` of the git user, else `unknown`.
fn actor(root: &Path) -> String {
    gob_git::Repo::discover(root)
        .ok()
        .and_then(|r| r.config_user())
        .map_or_else(|| "unknown".to_owned(), |(n, e)| format!("{n} <{e}>"))
}

/// Key to digest, as the probes report them.
type Digests = std::collections::BTreeMap<String, String>;

// frob:ticket 01MB6SF7NPGYQ66RVWZSGZ4KX7
/// The carried keys' digests as they stand after the move: lock/grimble rows, then approvals.
fn probe_after(job: &Job<'_>) -> Result<(Digests, Digests), StageError> {
    let c = job.carry;
    let inputs = Inputs::collect(job.root).map_err(other)?;
    let post = probe(&inputs, &[new_keys(&c.lock), new_keys(&c.grimble)].concat());
    let apost = approval_digests(job.root, &new_keys(&c.approvals));
    Ok((post, apost))
}

// frob:ticket 01MB6SF7NPGYQ66RVWZSGZ4KX7
/// Refuse when any carried key's digest or file fingerprint differs after the move.
fn digest_gate(job: &Job<'_>) -> Result<(), StageError> {
    let c = job.carry;
    let (post, apost) = probe_after(job)?;
    let bad: Vec<String> = [
        (&c.lock, &post),
        (&c.grimble, &post),
        (&c.approvals, &apost),
    ]
    .into_iter()
    .flat_map(|(plan, got)| digest_changes(plan, &c.pre, got))
    .collect();
    if bad.is_empty() {
        Ok(())
    } else {
        Err(StageError::Digest(bad))
    }
}

// frob:ticket 01MAECVN1QC1N2DKZFSMVVVAMW
/// One lock file rewritten: its symbol rows re-keyed by `plan`, then `finish` applied (approval subjects for `frob.lock`).
fn lock_file_edit(
    job: &Job<'_>,
    path: std::path::PathBuf,
    plan: &LockPlan,
    finish: &dyn Fn(LockFile) -> LockFile,
) -> Result<gob_fs::Edit, StageError> {
    let lock = LockFile::load(&path).map_err(other)?;
    let at = gob_time::Clock::now(&gob_time::SystemClock).precise();
    let who = Moved {
        actor: &actor(job.root),
        at: &at,
        reason: &format!("frob refactor move {} {}", job.target.path, job.to),
    };
    let after = rekeyed_lock(&lock, plan, &who)
        .map(finish)
        .and_then(|l| l.to_toml().map_err(|e| e.to_string()))
        .map_err(StageError::Other)?;
    let before = gob_fs::read_optional(&path).map_err(other)?;
    Ok(gob_fs::Edit {
        path,
        before,
        after,
    })
}

// frob:ticket 01MAECVN1QC1N2DKZFSMVVVAMW
/// The lock edits: verify the digests are unchanged after the move, then re-key `frob.lock` and `grimble.lock`.
fn lock_edits(job: &Job<'_>) -> Result<Vec<gob_fs::Edit>, StageError> {
    let c = job.carry;
    if c.is_empty() {
        return Ok(Vec::new());
    }
    digest_gate(job)?;
    let mut out = Vec::new();
    if !c.lock.is_empty() || !c.approvals.is_empty() {
        let finish = |l: LockFile| rekeyed_approvals(&l, &c.approvals);
        out.push(lock_file_edit(job, lock_path(job.root), &c.lock, &finish)?);
    }
    if !c.grimble.is_empty() {
        out.push(lock_file_edit(
            job,
            grimble_path(job.root),
            &c.grimble,
            &|l| l,
        )?);
    }
    Ok(out)
}

/// The subject of a baseline key after the move.
fn relocated<'a>(job: &'a Job<'a>) -> impl Fn(&str) -> String + 'a {
    move |s| replace_path(s, &job.target.path, job.to, job.target.is_dir).0
}

/// The baseline edit and per-key outcomes; a full check of the moved tree runs only when a key names the path.
fn baseline_edit(
    ctx: &Context,
    job: &Job<'_>,
) -> Result<(Option<gob_fs::Edit>, Vec<BaselineMove>), StageError> {
    let Ok(baseline) = Baseline::load(job.root) else {
        return Ok((None, Vec::new()));
    };
    let relocate = relocated(job);
    if baseline_moves(&baseline, job.target, &[], &relocate).is_empty() {
        return Ok((None, Vec::new()));
    }
    let report = crate::baseline_cmd::full_run(ctx, job.root).map_err(other)?;
    let findings: Vec<_> = report
        .findings
        .iter()
        .chain(report.suppressed.iter().map(|(f, _)| f))
        .cloned()
        .collect();
    let moves = baseline_moves(&baseline, job.target, &live_subjects(&findings), &relocate);
    if moves.iter().all(|m| m.new.is_none()) {
        return Ok((None, moves));
    }
    let path = job.root.join(baseline_file_name(job.root));
    let before = gob_fs::read_optional(&path).map_err(other)?;
    let after = rekeyed_baseline(&baseline, &moves, &relocate).render();
    Ok((
        Some(gob_fs::Edit {
            path,
            before,
            after,
        }),
        moves,
    ))
}

/// Read the moved tree and stage the lock and baseline rewrites; nothing is written.
///
/// # Errors
///
/// [`StageError::Digest`] when a carried row's digests differ after the move, else [`StageError::Other`].
pub fn stage(ctx: &Context, job: &Job<'_>) -> Result<Staged, StageError> {
    let mut edits: Vec<gob_fs::Edit> = lock_edits(job)?;
    let (b_edit, baseline) = baseline_edit(ctx, job)?;
    edits.extend(b_edit);
    Ok(Staged { edits, baseline })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::refactor_carry::collect;
    use gob_lock::{ApprovalEntry, LockFile};

    fn context(cwd: &Path) -> Context {
        Context {
            cwd: cwd.to_path_buf(),
            color: gob_diagnostics::ColorChoice::Never,
            json: true,
            verbosity: 0,
            format: gob_cli::FormatChoice::Json,
            quiet: false,
            dry_run: false,
            audience: gob_rules::Audience::Human,
            clock: std::sync::Arc::new(gob_time::SystemClock),
            env: gob_cli::Env::process(),
        }
    }

    fn accept_row(subject: &str) -> ApprovalEntry {
        toml::from_str(&format!(
            "subject = \"{subject}\"\nclass = \"accept\"\nfingerprint = \"f\"\nclaim = \"c\"\ndecision = \"approved\"\ntier = \"review\"\napproved_by = \"human:a@b\"\nassurance = \"claimed\"\nat = \"t\"\n"
        ))
        .expect("approval row")
    }

    /// A tree whose lock holds an unsigned approval of `src/a.rs`.
    fn moved_tree() -> tempfile::TempDir {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::create_dir_all(dir.path().join("src")).expect("mkdir");
        std::fs::write(dir.path().join("src/a.rs"), "fn f() {}\n").expect("write");
        let lock = LockFile {
            approvals: vec![accept_row("accept:src/a.rs:DOC001")],
            ..LockFile::default()
        };
        lock.save(&lock_path(dir.path())).expect("lock");
        dir
    }

    // frob:ticket 01MB72PN09T5CBW3687M48MYX4
    // frob:tests crates/frob/src/refactor_stage.rs::stage
    #[test]
    fn staging_a_move_with_nothing_carried_and_no_baseline_writes_nothing() {
        let dir = tempfile::tempdir().expect("tempdir");
        let target = Target::parse("src/a.rs", dir.path()).expect("target");
        let carry = Carry::default();
        let job = Job {
            root: dir.path(),
            target: &target,
            to: "src/b.rs",
            carry: &carry,
        };
        let staged = stage(&context(dir.path()), &job).expect("staged");
        assert!(staged.edits.is_empty());
        assert!(staged.baseline.is_empty());
    }

    // frob:ticket 01MB72PN09T5CBW3687M48MYX4
    // frob:tests crates/frob/src/refactor_stage.rs::stage
    #[test]
    fn a_pure_move_stages_the_approval_subject_rekey_without_writing_it() {
        let dir = moved_tree();
        let target = Target::parse("src/a.rs", dir.path()).expect("target");
        let carry = collect(dir.path(), &target, "src/b.rs");
        assert!(!carry.is_empty());
        std::fs::rename(dir.path().join("src/a.rs"), dir.path().join("src/b.rs")).expect("move");
        let job = Job {
            root: dir.path(),
            target: &target,
            to: "src/b.rs",
            carry: &carry,
        };
        let staged = stage(&context(dir.path()), &job).expect("staged");
        assert_eq!(staged.edits.len(), 1);
        let edit = &staged.edits[0];
        assert_eq!(edit.path, lock_path(dir.path()));
        assert!(
            edit.after.contains("accept:src/b.rs:DOC001"),
            "{}",
            edit.after
        );
        assert!(
            !edit.after.contains("accept:src/a.rs:DOC001"),
            "{}",
            edit.after
        );
        let on_disk = std::fs::read_to_string(lock_path(dir.path())).expect("read");
        assert_eq!(Some(on_disk), edit.before, "staging must not write");
    }

    // frob:ticket 01MB72PN09T5CBW3687M48MYX4
    // frob:tests crates/frob/src/refactor_stage.rs::stage
    #[test]
    fn a_move_that_changes_a_carried_file_is_refused_with_its_digest_rows() {
        let dir = moved_tree();
        let target = Target::parse("src/a.rs", dir.path()).expect("target");
        let carry = collect(dir.path(), &target, "src/b.rs");
        std::fs::remove_file(dir.path().join("src/a.rs")).expect("rm");
        std::fs::write(dir.path().join("src/b.rs"), "fn f() { changed() }\n").expect("write");
        let job = Job {
            root: dir.path(),
            target: &target,
            to: "src/b.rs",
            carry: &carry,
        };
        match stage(&context(dir.path()), &job) {
            Err(StageError::Digest(rows)) => {
                assert_eq!(rows.len(), 1, "{rows:?}");
                assert!(rows[0].contains("src/b.rs"), "{rows:?}");
            }
            other => panic!("expected a digest refusal, got {other:?}"),
        }
    }
}
