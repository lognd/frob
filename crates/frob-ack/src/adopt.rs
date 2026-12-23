//! `frob ack adopt:ADOPTnnn`: dismiss an adoption gap (`docs/design/shared/adoption.md` section 5, slice AD6).
//!
//! A dismissal is a `[[approval]]` row of class `adoption` and tier `self` that pins the fingerprint of the
//! detector's input bucket. It silences the gap until the bucket changes (the repository grew, a new lockfile
//! or workflow appeared) or its `--until` day passes. The judge is [`gob_check::adoption_state`].

use std::path::Path;

use gob_check::adoption::{Facts, bucket_fingerprint, detect_from};
use gob_check::adoption_state::{dismiss_subject, dismissal_row};
use gob_git::{CommitOptions, RelPath, Repo};
use gob_lock::{LockFile, file_name};
use gob_time::{Day, Stamp};

use crate::ack::AckOutcome;
use crate::error::AckError;
use crate::inputs::PRODUCT;

/// The prefix of an adoption target: `adopt:ADOPT003`.
pub const TARGET_PREFIX: &str = "adopt:";

/// True when `target` names an adoption gap rather than a symbol or path.
#[must_use]
pub fn is_adopt_target(target: &str) -> bool {
    target.starts_with(TARGET_PREFIX)
}

fn usage(message: String) -> AckError {
    AckError::Adopt(message)
}

/// The dismissal `frob ack adopt:...` plans or writes.
///
/// # Errors
///
/// A usage error when a target is not an open `ADOPT` gap, mixes with symbol targets, has no reason, or `until` is
/// not a day; a lock or git error when the row cannot be recorded.
// frob:ticket 01MAH1FX7SERRSB9Z7QG4HZ8V8
pub fn dismiss(
    root: &Path,
    targets: &[String],
    reason: Option<&str>,
    until: Option<&str>,
    at: Stamp,
    agent: bool,
    dry_run: bool,
) -> Result<AckOutcome, AckError> {
    if targets.iter().any(|t| !is_adopt_target(t)) {
        return Err(usage(
            "`adopt:` targets cannot be mixed with symbol targets; run `frob ack adopt:ADOPT003 --reason \"...\"` on its own"
                .to_owned(),
        ));
    }
    let reason = reason.map(str::trim).filter(|r| !r.is_empty()).ok_or_else(|| {
        usage(
            "dismissing a gap needs `--reason \"why it does not apply here\"`; the reason is kept in frob.lock and shown by `frob stale`"
                .to_owned(),
        )
    })?;
    let until_day = until
        .map(|u| {
            u.parse::<Day>().map_err(|_| {
                usage(format!(
                    "`--until {u}` is not a day; write it as YYYY-MM-DD"
                ))
            })
        })
        .transpose()?;
    let facts = Facts::collect(root);
    let open = detect_from(&facts, &std::collections::BTreeSet::new());
    let actor = actor(root, agent);
    let mut lock = LockFile::load(&root.join(file_name(PRODUCT)))?;
    let mut acked = Vec::new();
    for target in targets {
        let rule = target.trim_start_matches(TARGET_PREFIX);
        if !open.iter().any(|g| g.rule == rule) {
            let known: Vec<&str> = open.iter().map(|g| g.rule.as_str()).collect();
            let hint = if known.is_empty() {
                "no adoption gap is open; `frob next --all` lists what is".to_owned()
            } else {
                format!(
                    "open gaps: {}; `frob next --all` lists them",
                    known.join(", ")
                )
            };
            return Err(usage(format!(
                "`{target}` is not an open adoption gap ({hint})"
            )));
        }
        let row = dismissal_row(
            rule,
            bucket_fingerprint(rule, &facts),
            reason,
            until_day,
            &actor,
            &at.precise(),
        );
        lock.approvals
            .retain(|r| !(r.subject == row.subject && r.class == row.class));
        lock.approvals.push(row);
        acked.push(dismiss_subject(rule));
    }
    lock.approvals
        .sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
    acked.sort();
    let lock_file = file_name(PRODUCT);
    let mut out = AckOutcome {
        acked,
        commit: None,
        branch: None,
        lock_file: lock_file.clone(),
        reviewer: None,
        digest: None,
        downgrades: Vec::new(),
    };
    if dry_run {
        return Ok(out);
    }
    let message = format!(
        "ack: dismiss {} ({reason})",
        out.acked
            .iter()
            .map(|s| s.trim_start_matches(TARGET_PREFIX))
            .collect::<Vec<_>>()
            .join(", ")
    );
    let recorded = Repo::discover(root).map_or_else(
        |err| save_local(root, &lock_file, &lock, &err),
        |repo| commit_lock(&repo, &lock_file, &lock, &message),
    )?;
    if let Some((commit, branch)) = recorded {
        out.commit = Some(commit);
        out.branch = Some(branch);
    }
    Ok(out)
}

/// Commits `lock` to `lock_file` on the current branch of `repo`; the commit id and the branch.
// frob:ticket 01MAHAT23FWEHQSAM27D8BPH8R
fn commit_lock(
    repo: &Repo,
    lock_file: &str,
    lock: &LockFile,
    message: &str,
) -> Result<Option<(String, String)>, AckError> {
    let branch = repo.current_branch()?.ok_or(AckError::DetachedHead)?;
    let bytes = lock.to_toml()?.into_bytes();
    let files = vec![(RelPath::new(lock_file)?, Some(bytes))];
    let done = repo.commit_paths(&branch, &files, message, &CommitOptions::default())?;
    Ok(Some((done.oid.to_string(), branch)))
}

/// Writes `lock` to `lock_file` under `root` when there is no repository to commit to; nothing is committed.
// frob:ticket 01MAHAT23FWEHQSAM27D8BPH8R
fn save_local(
    root: &Path,
    lock_file: &str,
    lock: &LockFile,
    err: &gob_git::GitError,
) -> Result<Option<(String, String)>, AckError> {
    tracing::warn!(%err, "not a git repository; frob.lock written but not committed");
    lock.save(&root.join(lock_file))?;
    Ok(None)
}

/// The principal text a dismissal records: `human:EMAIL`, or `agent:EMAIL` when the session is not a person.
fn actor(root: &Path, agent: bool) -> String {
    let email = Repo::discover(root)
        .ok()
        .and_then(|r| r.config_user())
        .map_or_else(|| "unknown".to_owned(), |(_, e)| e);
    format!("{}:{email}", if agent { "agent" } else { "human" })
}

#[cfg(test)]
mod tests {
    use super::*;
    use gob_check::adoption::detect;
    use gob_check::adoption_state::without_dismissed;

    const ID: &str = "01MAH1FX7SERRSB9Z7QG4HZ8V8";

    fn repo_with_lock() -> tempfile::TempDir {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::write(dir.path().join("Cargo.lock"), "# lock\n").expect("Cargo.lock");
        dir
    }

    fn target() -> Vec<String> {
        vec!["adopt:ADOPT003".to_owned()]
    }

    fn at() -> Stamp {
        Stamp::from_unix(1_800_000_000)
    }

    fn open_ids(root: &Path, now: Stamp) -> (Vec<String>, Vec<String>) {
        let (open, dismissed) = without_dismissed(root, detect(root, &["frob.toml"]), Day::of(now));
        (open.into_iter().map(|g| g.rule).collect(), dismissed)
    }

    // frob:ticket 01MAH1FX7SERRSB9Z7QG4HZ8V8
    // frob:tests crates/frob-ack/src/adopt.rs::dismiss
    #[test]
    fn a_dismissal_silences_the_gap_until_its_bucket_changes() {
        let dir = repo_with_lock();
        assert_eq!(open_ids(dir.path(), at()).0, ["ADOPT003"], "ticket {ID}");
        let out = dismiss(
            dir.path(),
            &target(),
            Some("vetted by hand"),
            None,
            at(),
            false,
            false,
        )
        .expect("dismiss");
        assert_eq!(out.acked, ["adopt:ADOPT003"]);
        let (open, dismissed) = open_ids(dir.path(), at());
        assert!(open.is_empty(), "{open:?}");
        assert!(dismissed[0].contains("vetted by hand"), "{dismissed:?}");
        // The lockfile bucket is the lockfile names: it does not move while the same one stays.
        std::fs::write(dir.path().join("a.rs"), "").expect("code file");
        assert!(open_ids(dir.path(), at()).0.is_empty());
    }

    // frob:ticket 01MAH1FX7SERRSB9Z7QG4HZ8V8
    // frob:tests crates/frob-ack/src/adopt.rs::dismiss
    #[test]
    fn a_dismissal_resurfaces_when_a_workflow_joins_its_bucket() {
        let dir = tempfile::tempdir().expect("tempdir");
        let wf = dir.path().join(".github/workflows");
        std::fs::create_dir_all(&wf).expect("workflows");
        std::fs::write(wf.join("ci.yml"), "run: cargo test\n").expect("ci.yml");
        let gap = vec!["adopt:ADOPT004".to_owned()];
        assert_eq!(open_ids(dir.path(), at()).0, ["ADOPT004"]);
        dismiss(
            dir.path(),
            &gap,
            Some("checked elsewhere"),
            None,
            at(),
            true,
            false,
        )
        .expect("dismiss");
        assert!(open_ids(dir.path(), at()).0.is_empty());
        std::fs::write(wf.join("lint.yml"), "run: cargo clippy\n").expect("lint.yml");
        assert_eq!(open_ids(dir.path(), at()).0, ["ADOPT004"]);
    }

    // frob:ticket 01MAH1FX7SERRSB9Z7QG4HZ8V8
    // frob:tests crates/frob-ack/src/adopt.rs::dismiss
    #[test]
    fn a_dismissal_lapses_after_its_until_day() {
        let dir = repo_with_lock();
        dismiss(
            dir.path(),
            &target(),
            Some("later"),
            Some("2027-06-01"),
            at(),
            false,
            false,
        )
        .expect("dismiss");
        assert!(open_ids(dir.path(), at()).0.is_empty());
        let later = Stamp::from_unix(1_950_000_000);
        assert_eq!(open_ids(dir.path(), later).0, ["ADOPT003"]);
    }

    // frob:ticket 01MAH1FX7SERRSB9Z7QG4HZ8V8
    // frob:tests crates/frob-ack/src/adopt.rs::dismiss
    #[test]
    fn a_dismissal_needs_a_reason_an_open_gap_and_a_real_day() {
        let dir = repo_with_lock();
        let refused = |reason, until, targets: &[String]| {
            dismiss(dir.path(), targets, reason, until, at(), false, true)
                .expect_err("refused")
                .to_string()
        };
        assert!(refused(None, None, &target()).contains("--reason"));
        assert!(refused(Some("  "), None, &target()).contains("--reason"));
        assert!(refused(Some("r"), Some("soon"), &target()).contains("YYYY-MM-DD"));
        assert!(refused(Some("r"), None, &["adopt:ADOPT007".to_owned()]).contains("ADOPT003"));
        assert!(
            refused(
                Some("r"),
                None,
                &["adopt:ADOPT003".to_owned(), "sym".to_owned()]
            )
            .contains("mixed")
        );
        assert!(
            !dir.path().join("frob.lock").exists(),
            "refusals write nothing"
        );
    }
}
