//! The bounded, non-prompting `git ls-remote` probe behind `frob remote refresh` (`distributed-tickets.md` section 5.2).

use std::time::Duration;

use gob_exec::{Outcome, Spec};
use tracing::{debug, info, warn};

use crate::{GitError, Repo, SpawnClass, git_spec};

/// One advertised ref of a remote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteRef {
    /// Object id as git printed it (hex).
    pub oid: String,
    /// Full ref name such as `refs/heads/main`, or `HEAD`.
    pub name: String,
}

/// How an `ls-remote` ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RemoteProbe {
    /// The remote answered.
    Refs {
        /// The advertised refs matching the requested patterns (possibly none).
        refs: Vec<RemoteRef>,
        /// The branch the remote's `HEAD` points at, when it said (`--symref`).
        head_branch: Option<String>,
    },
    /// The timeout elapsed and the process was killed.
    TimedOut,
    /// git exited non-zero; `text` is its redacted output for classification.
    Failed {
        /// Exit code, or -1 when signaled.
        code: i32,
        /// Combined stdout and stderr.
        text: String,
    },
}

/// True when `oid` is a full object id as hex: 40 digits (SHA-1) or 64 (SHA-256).
fn is_hex_oid(oid: &str) -> bool {
    matches!(oid.len(), 40 | 64) && oid.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Parse `git ls-remote` output (`<oid>\t<ref>` per line); malformed lines, including ones whose
/// object id is not a full hex id, are skipped.
#[must_use]
// frob:ticket 01M91R3CYHZKMNNJK27QH11ZB9
pub fn parse_ls_remote(text: &str) -> Vec<RemoteRef> {
    text.lines()
        .filter_map(|l| {
            let (oid, name) = l.split_once('\t')?;
            let (oid, name) = (oid.trim(), name.trim());
            (is_hex_oid(oid) && !name.is_empty()).then(|| RemoteRef {
                oid: oid.to_owned(),
                name: name.to_owned(),
            })
        })
        .collect()
}

/// The branch a `--symref` line (`ref: refs/heads/main\tHEAD`) names, if any.
#[must_use]
pub fn parse_head_symref(text: &str) -> Option<String> {
    text.lines().find_map(|l| {
        let (lhs, rhs) = l.split_once('\t')?;
        let target = lhs.strip_prefix("ref:")?.trim();
        (rhs.trim() == "HEAD").then(|| {
            target
                .strip_prefix("refs/heads/")
                .unwrap_or(target)
                .to_owned()
        })
    })
}

/// The ssh command line with `BatchMode=yes` appended to the user's own `GIT_SSH_COMMAND`, so ssh can never prompt.
#[must_use]
pub fn batch_ssh_command(existing: Option<&str>) -> String {
    format!("{} -o BatchMode=yes", existing.unwrap_or("ssh"))
}

/// How a bounded `git fetch` or `git push` ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RemoteRun {
    /// git exited zero.
    Done,
    /// A push was refused because the remote ref was not at the expected value (lost the CAS) or is not a fast-forward.
    Rejected(String),
    /// The timeout elapsed and the process was killed; nothing changed.
    TimedOut,
    /// git exited non-zero for another reason (offline, auth, ...); `text` is its output.
    Failed {
        /// Exit code, or -1 when signaled.
        code: i32,
        /// Combined stdout and stderr.
        text: String,
    },
}

/// Refuse a remote name or URL that git could read as an option or a transport helper.
///
/// A `[sync] remote` is repository content: `--upload-pack=cmd` would run a program, and `ext::cmd`
/// is the helper transport that runs one by design.
///
/// # Errors
/// The reason the value is refused.
// frob:ticket 01M8MR4X2T05MNY56DRJ45Q4M7
pub fn validate_remote(remote: &str) -> Result<(), String> {
    if remote.is_empty() {
        return Err("it is empty".to_owned());
    }
    if remote.starts_with('-') {
        return Err("it starts with `-`, which git would read as an option".to_owned());
    }
    if remote.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err("it contains whitespace or a control character".to_owned());
    }
    if remote.contains("::") {
        return Err(
            "it names a transport helper (`<helper>::`), which can run a program".to_owned(),
        );
    }
    Ok(())
}

/// [`validate_remote`] as the error of a git spawn that has not happened.
pub(crate) fn check_remote(remote: &str) -> Result<(), GitError> {
    validate_remote(remote).map_err(|detail| GitError::Spawn {
        args: "remote".to_owned(),
        detail: format!("remote `{remote}` refused before any git spawn: {detail}"),
    })
}

/// Refuse a branch name that would change the shape of the refspec built from it.
///
/// `:` splits a refspec, `*` makes it a pattern, and the rest are not allowed in a ref name at all;
/// the structural rules follow `git check-ref-format`: no empty component (so no leading, trailing
/// or doubled `/`), no component starting with `.` or ending in `.lock`, no trailing `.`, and not
/// the lone name `@`.
///
/// # Errors
/// The reason the value is refused.
// frob:ticket 01M91R3CYHZKMNNJK27QH11ZB9
pub fn validate_branch(branch: &str) -> Result<(), String> {
    if branch.is_empty() || branch.starts_with('-') {
        return Err("it is empty or starts with `-`".to_owned());
    }
    if branch == "@" {
        return Err("it is the lone name `@`".to_owned());
    }
    check_branch_chars(branch)?;
    check_branch_components(branch)
}

/// The character-level rules of a branch name: no `..`, `@{`, control, space or refspec metas.
// frob:ticket 01M91R3CYHZKMNNJK27QH11ZB9
fn check_branch_chars(branch: &str) -> Result<(), String> {
    if branch.contains("..") || branch.contains("@{") {
        return Err("it contains `..` or `@{`".to_owned());
    }
    let bad = |c: char| c.is_control() || c.is_whitespace() || ":*?[\\^~".contains(c);
    if branch.chars().any(bad) {
        return Err("it contains a character a ref name cannot hold".to_owned());
    }
    Ok(())
}

/// The structural rules of a branch name: no trailing `.`, no bad `/`-separated component.
// frob:ticket 01M91R3CYHZKMNNJK27QH11ZB9
fn check_branch_components(branch: &str) -> Result<(), String> {
    if branch.ends_with('.') {
        return Err("it ends with `.`".to_owned());
    }
    let bad_part = |part: &str| {
        part.is_empty() || part.starts_with('.') || part.strip_suffix(".lock").is_some()
    };
    if branch.split('/').any(bad_part) {
        return Err(
            "it has an empty component or one that starts with `.` or ends with `.lock`".to_owned(),
        );
    }
    Ok(())
}

/// Refuse a ref or revision argument that git could read as an option or that carries whitespace,
/// a control character, `..`, or `:` (which would reshape a refspec built from it).
///
/// Unlike [`validate_branch`] it admits revision syntax (`~`, `^`) and object ids, since a push
/// source is often an object id; `what` names the argument in the reason.
///
/// # Errors
/// The reason the value is refused.
// frob:ticket 01M91R3CYHZKMNNJK27QH11ZB9
pub(crate) fn validate_rev_arg(what: &str, value: &str) -> Result<(), String> {
    if value.starts_with('-') {
        return Err(format!(
            "{what} starts with `-`, which git would read as an option"
        ));
    }
    if value.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err(format!("{what} contains whitespace or a control character"));
    }
    if value.contains("..") || value.contains(':') || value.contains("@{") {
        return Err(format!("{what} contains `..`, `:` or `@{{`"));
    }
    Ok(())
}

/// [`validate_rev_arg`] as the error of a git spawn that has not happened.
pub(crate) fn check_rev_arg(what: &str, value: &str) -> Result<(), GitError> {
    validate_rev_arg(what, value).map_err(|detail| GitError::Spawn {
        args: what.to_owned(),
        detail: format!("{what} `{value}` refused before any git spawn: {detail}"),
    })
}

/// Refuse a push refspec (`[+]<src>:<dst>`, `<ref>` or `:<dst>`) whose sides could be read as
/// options or carry whitespace, control characters or `..`.
///
/// # Errors
/// The reason the value is refused.
// frob:ticket 01M91R3CYHZKMNNJK27QH11ZB9
pub(crate) fn validate_refspec(refspec: &str) -> Result<(), String> {
    let body = refspec.strip_prefix('+').unwrap_or(refspec);
    if body.is_empty() {
        return Err("the refspec is empty".to_owned());
    }
    let (src, dst) = body.split_once(':').unwrap_or((body, ""));
    if dst.contains(':') {
        return Err("the refspec has more than one `:`".to_owned());
    }
    if body.starts_with('-') {
        return Err("the refspec starts with `-`, which git would read as an option".to_owned());
    }
    if body.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err("the refspec contains whitespace or a control character".to_owned());
    }
    if body.contains("..") {
        return Err("the refspec contains `..`".to_owned());
    }
    if src.starts_with('-') || dst.starts_with('-') {
        return Err("a refspec side starts with `-`".to_owned());
    }
    Ok(())
}

/// [`validate_refspec`] as the error of a git spawn that has not happened.
pub(crate) fn check_refspec(refspec: &str) -> Result<(), GitError> {
    validate_refspec(refspec).map_err(|detail| GitError::Spawn {
        args: "refspec".to_owned(),
        detail: format!("refspec `{refspec}` refused before any git spawn: {detail}"),
    })
}

/// The protocols a spawned network `git` may use; `ext::` and `fd::` (which run programs) are not
/// among them, so a repository-config remote cannot execute a command.
pub(crate) const ALLOWED_PROTOCOLS: &str = "file:git:http:https:ssh";

/// The environment pair that restricts a spawned git network operation to [`ALLOWED_PROTOCOLS`].
pub(crate) fn protocol_env() -> (String, String) {
    (
        "GIT_ALLOW_PROTOCOL".to_owned(),
        ALLOWED_PROTOCOLS.to_owned(),
    )
}

/// [`validate_branch`] as the error of a git spawn that has not happened.
pub(crate) fn check_branch(branch: &str) -> Result<(), GitError> {
    validate_branch(branch).map_err(|detail| GitError::Spawn {
        args: "branch".to_owned(),
        detail: format!("branch `{branch}` refused before any git spawn: {detail}"),
    })
}

/// Whether `text` (git push stderr) says the remote refused the update because the ref moved.
#[must_use]
pub fn is_push_rejection(text: &str) -> bool {
    [
        "stale info",
        "[rejected]",
        "non-fast-forward",
        "fetch first",
    ]
    .iter()
    .any(|m| text.contains(m))
}

impl Repo {
    /// Ask `remote` for `patterns` within `timeout`, never prompting for credentials.
    ///
    /// Spawns `git ls-remote` (class [`SpawnClass::GitLsRemote`]) with `GIT_TERMINAL_PROMPT=0`
    /// and ssh `BatchMode=yes`; a hung remote is killed at `timeout`.
    ///
    /// # Errors
    /// [`GitError::Spawn`] when git cannot be started; timeouts and non-zero exits are values of [`RemoteProbe`].
    pub fn ls_remote(
        &self,
        remote: &str,
        patterns: &[String],
        timeout: Duration,
    ) -> Result<RemoteProbe, GitError> {
        check_remote(remote)?;
        let mut args = vec![
            "ls-remote".to_owned(),
            "--symref".to_owned(),
            "--".to_owned(),
            remote.to_owned(),
        ];
        args.extend(patterns.iter().cloned());
        let spec = self.remote_spec(args.clone(), timeout);
        let joined = args.join(" ");
        info!(class = SpawnClass::GitLsRemote.label(), args = %joined, "spawn ls-remote");
        let out = self.runner.run(&spec).map_err(|e| GitError::Spawn {
            args: joined,
            detail: e.to_string(),
        })?;
        let probe = match out.status {
            Outcome::Exited(0) => RemoteProbe::Refs {
                refs: parse_ls_remote(&out.stdout_raw),
                head_branch: parse_head_symref(&out.stdout_raw),
            },
            Outcome::Exited(code) => RemoteProbe::Failed {
                code,
                text: format!("{}{}", out.stdout, out.stderr),
            },
            Outcome::Signaled => RemoteProbe::Failed {
                code: -1,
                text: out.stderr,
            },
            Outcome::TimedOut => RemoteProbe::TimedOut,
        };
        match &probe {
            RemoteProbe::Refs { refs, .. } => {
                debug!(remote, refs = refs.len(), "ls-remote answered");
            }
            other => warn!(remote, outcome = ?other, "ls-remote did not answer"),
        }
        Ok(probe)
    }

    /// The non-prompting, bounded `git` spec every remote spawn shares.
    fn remote_spec(&self, args: Vec<String>, timeout: Duration) -> Spec {
        let cwd = self.work_dir().unwrap_or_else(|| self.git_dir());
        let ssh = batch_ssh_command(std::env::var("GIT_SSH_COMMAND").ok().as_deref());
        let mut spec = git_spec(cwd, args, timeout);
        spec.env = vec![
            ("GIT_TERMINAL_PROMPT".to_owned(), "0".to_owned()),
            ("GIT_SSH_COMMAND".to_owned(), ssh),
            protocol_env(),
        ];
        spec
    }

    fn run_remote(
        &self,
        class: SpawnClass,
        args: Vec<String>,
        timeout: Duration,
    ) -> Result<RemoteRun, GitError> {
        let joined = args.join(" ");
        let spec = self.remote_spec(args, timeout);
        info!(class = class.label(), args = %joined, "spawn remote");
        let out = self.runner.run(&spec).map_err(|e| GitError::Spawn {
            args: joined,
            detail: e.to_string(),
        })?;
        let text = format!("{}{}", out.stdout, out.stderr);
        let run = match out.status {
            Outcome::Exited(0) => RemoteRun::Done,
            Outcome::Exited(_) if is_push_rejection(&text) => RemoteRun::Rejected(text),
            Outcome::Exited(code) => RemoteRun::Failed { code, text },
            Outcome::Signaled => RemoteRun::Failed {
                code: -1,
                text: out.stderr,
            },
            Outcome::TimedOut => RemoteRun::TimedOut,
        };
        match &run {
            RemoteRun::Done => debug!(class = class.label(), "remote command done"),
            other => {
                warn!(class = class.label(), outcome = ?other, "remote command did not complete");
            }
        }
        Ok(run)
    }

    /// Fetch exactly `refspecs` from `remote` within `timeout`, never prompting, no tags, no submodule recursion.
    ///
    /// A killed fetch leaves the repository as it was (git updates refs only after the pack is in).
    ///
    /// # Errors
    /// [`GitError::Spawn`] when git cannot be started; timeouts and non-zero exits are values of [`RemoteRun`].
    // frob:ticket 01M5CW049SPSRGGP5ENQD7BPB3
    pub fn fetch_refs(
        &self,
        remote: &str,
        refspecs: &[String],
        timeout: Duration,
    ) -> Result<RemoteRun, GitError> {
        check_remote(remote)?;
        let mut args: Vec<String> = [
            "fetch",
            "--no-tags",
            "--no-recurse-submodules",
            "--quiet",
            "--",
            remote,
        ]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
        args.extend(refspecs.iter().cloned());
        self.run_remote(SpawnClass::GitFetch, args, timeout)
    }

    /// Push local `src` to `dst` on `remote` only if the remote `dst` still equals `expected` (`None` = must not exist).
    ///
    /// Spawns `git push --force-with-lease=<dst>:<expected>`, the server-side compare-and-swap; a lost
    /// race is [`RemoteRun::Rejected`].
    ///
    /// # Errors
    /// [`GitError::Spawn`] when git cannot be started.
    // frob:ticket 01M5CW049SPSRGGP5ENQD7BPB3
    pub fn push_cas(
        &self,
        remote: &str,
        src: &str,
        dst: &str,
        expected: Option<&str>,
        timeout: Duration,
    ) -> Result<RemoteRun, GitError> {
        check_remote(remote)?;
        // an empty source deletes the destination; the expected value is an object id or empty
        if !src.is_empty() {
            check_rev_arg("push source", src)?;
        }
        check_rev_arg("push destination", dst)?;
        if dst.is_empty() {
            return Err(GitError::Spawn {
                args: "push destination".to_owned(),
                detail: "push destination refused before any git spawn: it is empty".to_owned(),
            });
        }
        check_rev_arg("expected value", expected.unwrap_or(""))?;
        let args = vec![
            "push".to_owned(),
            "--quiet".to_owned(),
            format!("--force-with-lease={dst}:{}", expected.unwrap_or("")),
            "--".to_owned(),
            remote.to_owned(),
            format!("{src}:{dst}"),
        ];
        self.run_remote(SpawnClass::GitPush, args, timeout)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OID_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const OID_B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

    // frob:tests crates/gob-git/src/remote.rs::parse_ls_remote
    #[test]
    fn parses_ls_remote_lines() {
        let r = parse_ls_remote(&format!(
            "{OID_A}\trefs/heads/main\n{OID_B}\tHEAD\nbroken\n"
        ));
        assert_eq!(r.len(), 2);
        assert_eq!(r[0].name, "refs/heads/main");
        assert_eq!(r[1].oid, OID_B);
    }

    // frob:tests crates/gob-git/src/remote.rs::parse_ls_remote
    // frob:ticket 01M91R3CYHZKMNNJK27QH11ZB9
    #[test]
    fn an_ls_remote_line_whose_oid_is_not_full_hex_is_skipped() {
        let short = format!("abc\trefs/heads/a\n{OID_A}0\trefs/heads/b\n");
        let nonhex = format!("{}\trefs/heads/c\n", "z".repeat(40));
        assert!(parse_ls_remote(&short).is_empty());
        assert!(parse_ls_remote(&nonhex).is_empty());
    }

    // frob:tests crates/gob-git/src/remote.rs::parse_head_symref
    #[test]
    fn parses_symref_head() {
        let t = format!("ref: refs/heads/main\tHEAD\n{OID_A}\tHEAD\n{OID_A}\trefs/heads/main\n");
        assert_eq!(parse_head_symref(&t).as_deref(), Some("main"));
        assert_eq!(parse_ls_remote(&t).len(), 2);
        assert_eq!(parse_head_symref(&format!("{OID_A}\tHEAD\n")), None);
    }

    // frob:ticket 01M8MR4X2T05MNY56DRJ45Q4M7
    // frob:tests crates/gob-git/src/remote.rs::validate_remote
    #[test]
    fn option_like_and_helper_remotes_are_refused() {
        for bad in [
            "",
            "--upload-pack=touch pwned",
            "-oProxyCommand=x",
            "ext::sh -c evil",
            "fd::3",
            "origin\nx",
            "a b",
        ] {
            assert!(validate_remote(bad).is_err(), "{bad:?}");
        }
        for good in [
            "origin",
            "git@host:org/repo.git",
            "https://h/x.git",
            "../peer",
        ] {
            assert!(validate_remote(good).is_ok(), "{good}");
        }
    }

    // frob:ticket 01M8MR4X2T05MNY56DRJ45Q4M7
    // frob:tests crates/gob-git/src/remote.rs::validate_remote
    #[test]
    fn a_dash_remote_is_refused_before_any_git_spawn() {
        let dir = tempfile::tempdir().expect("tempdir");
        let Ok(repo) = crate::Repo::init(dir.path()) else {
            return;
        };
        let t = Duration::from_secs(5);
        assert!(repo.ls_remote("--upload-pack=x", &[], t).is_err());
        assert!(repo.fetch_refs("--upload-pack=x", &[], t).is_err());
        assert!(
            repo.push_cas("--receive-pack=x", "a", "b", None, t)
                .is_err()
        );
        assert!(repo.push("--receive-pack=x", "a:b").is_err());
        assert!(repo.fetch_branch("--upload-pack=x", "main").is_err());
    }

    // frob:tests crates/gob-git/src/remote.rs::validate_branch
    #[test]
    fn a_branch_that_would_reshape_a_refspec_is_refused() {
        for bad in ["", "-x", "a:b", "a*", "a b", "a..b", "a\\b", "a@{1}", "a^"] {
            assert!(validate_branch(bad).is_err(), "{bad:?}");
        }
        for good in ["main", "ticket/01ABC", "feature-x.y"] {
            assert!(validate_branch(good).is_ok(), "{good}");
        }
    }

    // frob:tests crates/gob-git/src/remote.rs::validate_branch
    // frob:ticket 01M91R3CYHZKMNNJK27QH11ZB9
    #[test]
    fn a_branch_git_check_ref_format_refuses_is_refused() {
        for bad in [
            "a/", "/a", "a//b", "a.lock", "a/b.lock", "@", "a.", ".a", "a/.b",
        ] {
            assert!(validate_branch(bad).is_err(), "{bad:?}");
        }
        for good in ["@x", "a.locks", "a/b", "v1.2"] {
            assert!(validate_branch(good).is_ok(), "{good}");
        }
    }

    // frob:tests crates/gob-git/src/remote.rs::validate_rev_arg
    // frob:ticket 01M91R3CYHZKMNNJK27QH11ZB9
    #[test]
    fn an_option_like_or_spaced_revision_argument_is_refused() {
        for bad in [
            "-x", "--exec=y", "a b", "a
b", "a..b", "a:b",
        ] {
            assert!(validate_rev_arg("x", bad).is_err(), "{bad:?}");
        }
        for good in ["main", "origin/main", "HEAD~1", OID_A] {
            assert!(validate_rev_arg("x", good).is_ok(), "{good}");
        }
    }

    // frob:tests crates/gob-git/src/remote.rs::validate_refspec
    // frob:ticket 01M91R3CYHZKMNNJK27QH11ZB9
    #[test]
    fn a_hostile_push_refspec_is_refused() {
        for bad in ["", "-f", "a:-b", "--delete", "a b:c", "a..b:c", "a:b:c"] {
            assert!(validate_refspec(bad).is_err(), "{bad:?}");
        }
        for good in [
            "refs/heads/x",
            "+refs/heads/x:refs/heads/y",
            ":refs/heads/gone",
        ] {
            assert!(validate_refspec(good).is_ok(), "{good}");
        }
    }

    // frob:tests crates/gob-git/src/remote.rs::check_rev_arg
    // frob:ticket 01M91R3CYHZKMNNJK27QH11ZB9
    #[test]
    fn push_and_worktree_add_refuse_hostile_arguments_before_spawning() {
        let dir = tempfile::tempdir().expect("tempdir");
        let Ok(repo) = crate::Repo::init(dir.path()) else {
            return;
        };
        let t = Duration::from_secs(5);
        assert!(repo.push("origin", "--delete").is_err());
        assert!(
            repo.push_cas("origin", "-x", "refs/heads/b", None, t)
                .is_err()
        );
        assert!(repo.push_cas("origin", "a", "--b", None, t).is_err());
        assert!(
            repo.push_cas("origin", "a", "refs/heads/b", Some("--x"), t)
                .is_err()
        );
        let path = dir.path().join("wt");
        assert!(repo.worktree_add(&path, "-b", "main").is_err());
        assert!(repo.worktree_add(&path, "ok", "--x").is_err());
    }

    // frob:tests crates/gob-git/src/remote.rs::protocol_env
    // frob:ticket 01M91R3CYHZKMNNJK27QH11ZB9
    #[test]
    fn the_protocol_allow_list_has_no_program_running_transport() {
        let (key, value) = protocol_env();
        assert_eq!(key, "GIT_ALLOW_PROTOCOL");
        assert!(!value.split(':').any(|p| p == "ext" || p == "fd"));
    }

    // frob:tests crates/gob-git/src/remote.rs::check_branch
    #[test]
    fn fetch_branch_refuses_a_refspec_shaped_branch_before_spawning() {
        let dir = tempfile::tempdir().expect("tempdir");
        let Ok(repo) = crate::Repo::init(dir.path()) else {
            return;
        };
        let err = repo
            .fetch_branch("origin", "a:refs/heads/b")
            .expect_err("refused");
        assert!(
            err.to_string().contains("refused before any git spawn"),
            "{err}"
        );
    }

    #[test]
    fn ssh_command_gains_batch_mode() {
        assert_eq!(batch_ssh_command(None), "ssh -o BatchMode=yes");
        assert_eq!(
            batch_ssh_command(Some("ssh -i k")),
            "ssh -i k -o BatchMode=yes"
        );
    }
}
