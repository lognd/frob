//! The `ack` verb: attest the current digests of bound flows and symbols in `grimble.lock`.
//!
//! The decision is [`grimble_bind::ack::plan_ack`] over the gob-lock planner; this module only
//! binds the repository, then commits the lock on the current branch through `gob-git` (or writes
//! it atomically when the root is not a repository). Mirrors `frob ack` without linking frob.

// frob:ticket 01M3Z714820D1SK6X44T9R1B70
// frob:ticket 01M4D6NMS0EQA0B6NB9KEBHDRN

use std::path::Path;

use gob_cli::clap::{ArgAction, ArgMatches};
use gob_cli::{CliError, Command, Context, Outcome, Payload, Refusal, RefusalClass};
use gob_diagnostics::RemedyCommand;
use gob_git::{CommitOptions, RelPath, Repo};
use gob_lock::PlanError;
use grimble_bind::PRODUCT;
use grimble_bind::ack::{AckError, AckRequest, plan_ack};
use grimble_bind::grant_ack;
use schemars::JsonSchema;
use serde::Serialize;

use crate::agent_review::{
    AgentReview, Granted, Judged, authorize_agent, judge_grants, target_digest,
};
use crate::presence::authorize;
use crate::workspace::{check_error, locate_root};
use gob_cli::Presence;

/// Output of `ack`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct AckData {
    /// Symrefs and flow keys whose lock entry was added, changed or re-keyed.
    pub acked: Vec<String>,
    /// `[old, new]` anchors re-keyed by `--rename`.
    pub renamed: Vec<[String; 2]>,
    /// Stale entries re-attested by a scheme migration.
    pub reattested: Vec<String>,
    /// Stale entries whose subject vanished, removed by the migration.
    pub dropped: Vec<String>,
    /// The commit that recorded the lock, when one was made.
    pub commit: Option<String>,
    /// The branch committed on.
    pub branch: Option<String>,
    /// Grants approved by `approve grants` (`node: grant`).
    pub grants: Vec<String>,
    /// The lock file, repo-relative (the grant ledger under `approve grants`).
    pub lock_file: String,
    /// True when nothing was written because of `--dry-run`.
    pub dry_run: bool,
    /// Under `approve grants`: the digest of the pending grants and their sources, which a reviewer agent
    /// quotes as `--reviewed-digest`; empty when nothing is pending.
    pub digest: String,
    /// The reviewer agent that approved, when the approval is an agent's rather than a person's.
    pub reviewer_agent: Option<String>,
}

/// Acknowledge flows and symbols: record their digests in grimble.lock and commit it on the current branch.
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "ack",
    product = "grimble",
    dry_run,
    exits(ok, usage, refused, internal)
)]
pub struct Ack {
    targets: Vec<String>,
    all: bool,
    reason: Option<String>,
    renames: Vec<(String, String)>,
}

/// The refusal or usage error an [`AckError`] becomes.
fn cli_error(e: AckError) -> CliError {
    match &e {
        AckError::Resolve { .. }
        | AckError::Plan(_)
        | AckError::Rename { .. }
        | AckError::ReasonRequired => CliError::Usage(e.to_string()),
        AckError::Refused { .. } => Refusal::new(
            "E-ACK-REFUSED",
            RefusalClass::GuardNeedsAction,
            e.to_string(),
        )
        // Decision (~ZM895NQ): prose; binding is an edit to source or a language choice, no single command names it.
        .with_remedy("bind the identity at Must (a selector or grimble:binds) in a language at F2 or above, then rerun")
        .into(),
        AckError::Lock(_) => CliError::internal(e),
    }
}

/// Walk and bind the repository at `root` through the same entry point `grimble check` uses.
fn bind_root(root: &Path) -> Result<grimble_bind::Binding, CliError> {
    grimble_check::bind_repo(root).map_err(check_error)
}

/// The error a failed git write becomes: a missing author is the same `E-GIT-IDENTITY` refusal
/// `frob ack` gives, carrying the `git config` remedy; anything else is internal.
// frob:ticket 01M9N1MFK9AZQ3921PNAZFH07W
fn git_write_error(e: gob_git::GitError) -> CliError {
    match e {
        gob_git::GitError::NoIdentity => Refusal::new(
            e.code(),
            RefusalClass::GuardNeedsAction,
            e.to_string(),
        )
        .with_remedy(
            "run: git config user.name \"Your Name\"  and  git config user.email \"you@example.com\"  (add --global to set them for every repository), then rerun",
        )
        .into(),
        other => CliError::internal(other),
    }
}

/// Commit `bytes` as the repo-relative file `name` (the lock or the grant ledger) on the current branch; `None` outside a repository (written plainly).
fn write_lock(
    root: &Path,
    name: &str,
    bytes: Vec<u8>,
    extra: &[(String, Vec<u8>)],
    message: &str,
) -> Result<(Option<String>, Option<String>), CliError> {
    match Repo::discover(root) {
        Ok(repo) => {
            let branch = repo
                .current_branch()
                .map_err(CliError::internal)?
                .ok_or_else(|| {
                    CliError::from(
                        Refusal::new(
                            "E-ACK-DETACHED",
                            RefusalClass::GuardNeedsAction,
                            "E-ACK-DETACHED: HEAD is detached; check out a branch before acking",
                        )
                        .with_command(RemedyCommand::new("git", "switch").arg("<branch>")),
                    )
                })?;
            let rel = RelPath::new(name.to_owned()).map_err(CliError::internal)?;
            let mut files = vec![(rel, Some(bytes))];
            for (n, b) in extra {
                files.push((
                    RelPath::new(n.clone()).map_err(CliError::internal)?,
                    Some(b.clone()),
                ));
            }
            let done = repo
                .commit_paths(&branch, &files, message, &CommitOptions::default())
                .map_err(git_write_error)?;
            tracing::info!(%branch, commit = %done.oid, file = name, "ack committed");
            Ok((Some(done.oid.to_string()), Some(branch)))
        }
        Err(err) => {
            tracing::warn!(%err, file = name, "not a git repository; written but not committed");
            let path = root.join(name);
            gob_fs::write_atomic(&path, &bytes).map_err(CliError::internal)?;
            for (n, b) in extra {
                gob_fs::write_atomic(&root.join(n), b).map_err(CliError::internal)?;
            }
            Ok((None, None))
        }
    }
}

// frob:ticket 01M9N1MMYQ9B2SH1BY760HR8Z0
// frob:ticket 01MA0G55T476Y9B63SQ63D9BSC
/// Approve every pending grant under `root`: as the git user when `presence` is a listed attester,
/// or as the named reviewer agent when `agent` is given and passes [`authorize_agent`].
/// A dry run writes nothing, so it needs no attester and lists the pending grants and their digest to an agent too.
///
/// # Errors
///
/// `E-ATTEST-NOT-HUMAN` or `E-ATTEST-NOT-ATTESTER` when nobody here may approve, or an `E-REVIEW-*`
/// refusal for a reviewer agent; a usage or internal error when the repository cannot be bound or
/// the ledger written.
pub fn ack_grants(
    root: &Path,
    presence: &Presence,
    agent: Option<&AgentReview>,
    reason: &str,
    at: &str,
    dry_run: bool,
) -> Result<AckData, CliError> {
    ack_grants_with(root, presence, agent, None, reason, at, dry_run)
}

/// The digest of the pending grants, empty when none are pending.
// frob:ticket 01MA5KJZNKWY8V79RNCWAAFRKG
fn pending_digest(root: &Path, pending: &[grant_ack::Pending]) -> Result<String, CliError> {
    if pending.is_empty() {
        Ok(String::new())
    } else {
        target_digest(root, pending)
    }
}

/// The commit message of a grants ack.
// frob:ticket 01MA5KJZNKWY8V79RNCWAAFRKG
fn grants_message(data: &AckData, reason: &str) -> String {
    match &data.reviewer_agent {
        Some(name) => format!(
            "ack: {} grants (reviewer agent {name}, digest {})\n\n{reason}",
            data.grants.len(),
            data.digest
        ),
        None => format!("ack: {} grants\n\n{reason}", data.grants.len()),
    }
}

/// The verdict documents a judged ack commits beside the ledger.
// frob:ticket 01MA5KJZNKWY8V79RNCWAAFRKG
fn verdict_files(granted: Option<&Granted>) -> Vec<(String, Vec<u8>)> {
    granted
        .iter()
        .flat_map(|g| g.docs.iter())
        .map(|(d, doc)| (gob_review::verdict_path(d), doc.clone().into_bytes()))
        .collect()
}

/// [`ack_grants`] with the runner-judged path (`--review`, `--reviewer`, `--verdict`): the same
/// approval, a row only when [`judge_grants`] approves, and the verdict stored beside the ledger.
///
/// # Errors
///
/// As [`ack_grants`], and an `E-REVIEW-*` refusal from the judged path.
// frob:ticket 01MA5KJZNKWY8V79RNCWAAFRKG
pub fn ack_grants_with(
    root: &Path,
    presence: &Presence,
    agent: Option<&AgentReview>,
    judged: Option<&Judged>,
    reason: &str,
    at: &str,
    dry_run: bool,
) -> Result<AckData, CliError> {
    let identity = Repo::discover(root)
        .ok()
        .and_then(|r| r.config_user())
        .map(|(_, email)| email);
    let person = if dry_run || agent.is_some() || judged.is_some() {
        None
    } else {
        Some(authorize(
            presence,
            identity.as_deref(),
            &grant_ack::attesters(root),
        )?)
    };
    let binding = bind_root(root)?;
    let pending = &binding.grants.pending;
    let digest = pending_digest(root, pending)?;
    let mut granted = None;
    let who = match (person, agent, judged) {
        (Some(p), _, _) => p,
        (None, _, _) if dry_run => "dry-run".to_owned(),
        (None, Some(_), Some(_)) => {
            return Err(CliError::Usage(
                "--review/--verdict do not combine with --reviewer-agent".to_owned(),
            ));
        }
        (None, None, Some(j)) if pending.is_empty() => {
            return Err(CliError::Usage(format!(
                "nothing is pending, so {} has nothing to review",
                if j.review { "--review" } else { "--verdict" }
            )));
        }
        (None, None, Some(j)) => {
            let fresh = || {
                let b = bind_root(root)?;
                let d = pending_digest(root, &b.grants.pending)?;
                Ok((b.grants.pending, d))
            };
            let g = judge_grants(root, j, reason, pending, &digest, &fresh)?;
            let who = g.who.clone();
            granted = Some(g);
            who
        }
        (None, Some(a), None) => authorize_agent(root, a, reason, pending, &digest)?,
        (None, None, None) => return Err(CliError::internal("no approver was resolved")),
    };
    let reviewer_agent = agent
        .map(|a| a.name.clone())
        .or_else(|| {
            granted
                .as_ref()
                .map(|g| g.who.trim_start_matches(gob_lock::AGENT_PREFIX).to_owned())
        })
        .filter(|_| !dry_run);
    let (reviewed, verdict) = match &granted {
        Some(g) => (g.reviewed.as_str(), g.verdict.as_str()),
        None if reviewer_agent.is_some() => (digest.as_str(), ""),
        None => ("", ""),
    };
    let existing = grant_ack::load(root)
        .map_err(|e| CliError::Usage(e.to_string()))?
        .unwrap_or_default();
    let next = grant_ack::approve_with(
        &binding.grants,
        &existing,
        &who,
        (reviewed, verdict),
        reason,
        at,
    );
    let extra = verdict_files(granted.as_ref());
    let grants: Vec<String> = binding
        .grants
        .pending
        .iter()
        .map(|p| format!("{}: {}", p.node, p.name))
        .collect();
    tracing::info!(%who, approved = grants.len(), dry_run, "grant ack planned");
    let mut data = AckData {
        acked: Vec::new(),
        renamed: Vec::new(),
        reattested: Vec::new(),
        dropped: Vec::new(),
        commit: None,
        branch: None,
        grants,
        lock_file: grant_ack::LEDGER_FILE.to_owned(),
        dry_run,
        digest,
        reviewer_agent,
    };
    let changed = next != existing;
    if !dry_run && changed {
        let message = grants_message(&data, reason);
        let bytes = grant_ack::render(&next).into_bytes();
        let (commit, branch) = write_lock(root, grant_ack::LEDGER_FILE, bytes, &extra, &message)?;
        data.commit = commit;
        data.branch = branch;
    }
    Ok(data)
}

impl Ack {
    /// The argument errors that need no repository: refused before the slow bind.
    fn precheck(&self) -> Result<(), AckError> {
        if self.reason.as_deref().is_none_or(|r| r.trim().is_empty()) {
            return Err(AckError::ReasonRequired);
        }
        if self.targets.is_empty() && !self.all && self.renames.is_empty() {
            return Err(AckError::Plan(PlanError::NothingToAck));
        }
        Ok(())
    }
}

/// `Ack` flags.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct AckArgs {
    #[arg(
        num_args = 0..,
        value_name = "ENTITY|SYMREF|FLOW",
        help = "A flow (flow/NAME), a contract, a symref or a path; acking a flow covers both ends"
    )]
    targets: Vec<String>,
    #[arg(
        long,
        help = "Re-ack every acked entry that still exists; with --reason it migrates a stale lock"
    )]
    all: bool,
    #[arg(
        long,
        value_name = "TEXT",
        help = "Why the current state is acknowledged (required)"
    )]
    reason: Option<String>,
    #[arg(
        long,
        num_args = 2,
        value_names = ["OLD", "NEW"],
        action = ArgAction::Append,
        help = "Carry the lock entry of a vanished identity to the one that holds its Body now"
    )]
    rename: Vec<String>,
}

impl Command for Ack {
    type Data = AckData;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<AckArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<AckArgs>(m)?;
        Ok(Self {
            targets: a.targets,
            all: a.all,
            reason: a.reason,
            renames: a
                .rename
                .as_chunks::<2>()
                .0
                .iter()
                .map(|[a, b]| (a.clone(), b.clone()))
                .collect(),
        })
    }

    fn run(&self, ctx: &Context) -> Outcome<AckData> {
        self.precheck().map_err(cli_error)?;
        let root = locate_root(&ctx.cwd);
        if self.all && self.targets.is_empty() && self.renames.is_empty() {
            let lock = gob_lock::LockFile::load(&root.join(gob_lock::file_name(PRODUCT)))
                .map_err(|e| cli_error(AckError::Lock(e)))?;
            if lock.entries.is_empty() && lock.flows.is_empty() {
                return Err(cli_error(AckError::Plan(PlanError::NothingToAck)));
            }
        }
        let binding = bind_root(&root)?;
        let actor = Repo::discover(&root)
            .ok()
            .and_then(|r| r.config_user())
            .map_or_else(|| "unknown".to_owned(), |(n, e)| format!("{n} <{e}>"));
        let planned = plan_ack(
            &binding,
            &root,
            &AckRequest {
                targets: self.targets.clone(),
                all: self.all,
                reason: self.reason.clone(),
                renames: self.renames.clone(),
                actor,
                at: ctx.clock.now().precise(),
            },
        )
        .map_err(cli_error)?;
        let plan = planned.plan;
        let mut data = AckData {
            acked: plan.acked,
            renamed: planned.renamed.into_iter().map(|(a, b)| [a, b]).collect(),
            reattested: plan.reattested.iter().map(|r| r.key.clone()).collect(),
            dropped: plan.dropped,
            commit: None,
            branch: None,
            grants: Vec::new(),
            lock_file: gob_lock::file_name(PRODUCT),
            dry_run: ctx.dry_run,
            digest: String::new(),
            reviewer_agent: None,
        };
        let already = data.acked.is_empty() && data.reattested.is_empty();
        if !ctx.dry_run && !already {
            let bytes = plan
                .lock
                .to_toml()
                .map_err(CliError::internal)?
                .into_bytes();
            let n = data.acked.len().max(data.reattested.len());
            let message = match &self.reason {
                Some(r) => format!("ack: {n} entries\n\n{r}"),
                None => format!("ack: {n} entries"),
            };
            let (commit, branch) =
                write_lock(&root, &gob_lock::file_name(PRODUCT), bytes, &[], &message)?;
            data.commit = commit;
            data.branch = branch;
        }
        Ok(Payload::new(data).with_already(already))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/grimble/src/ack.rs::git_write_error
    // frob:ticket 01M9N1MFK9AZQ3921PNAZFH07W
    #[test]
    fn a_missing_git_identity_is_a_refusal_with_the_config_remedy() {
        let CliError::Refusal(r) = git_write_error(gob_git::GitError::NoIdentity) else {
            panic!("expected a refusal");
        };
        assert_eq!(r.code, "E-GIT-IDENTITY");
        let remedy = r.remedy.expect("remedy");
        assert!(remedy.contains("user.name") && remedy.contains("user.email"));
    }

    // frob:tests crates/grimble/src/ack.rs::git_write_error
    // frob:ticket 01M9N1MFK9AZQ3921PNAZFH07W
    #[test]
    fn any_other_git_failure_stays_internal() {
        let e = git_write_error(gob_git::GitError::BadPath("x".to_owned()));
        assert!(matches!(e, CliError::Internal(_)));
    }
}
