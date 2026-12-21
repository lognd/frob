//! The `ack` verb: attest the current digests of bound flows and symbols in `grimble.lock`.
//!
//! The decision is [`grimble_bind::ack::plan_ack`] over the gob-lock planner; this module only
//! binds the repository, then commits the lock on the current branch through `gob-git` (or writes
//! it atomically when the root is not a repository). Mirrors `frob ack` without linking frob.

// frob:ticket 01M3Z714820D1SK6X44T9R1B70
// frob:ticket 01M4D6NMS0EQA0B6NB9KEBHDRN

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use gob_cli::clap::{ArgAction, ArgMatches};
use gob_cli::{CliError, Command, Context, Outcome, Payload, Refusal, RefusalClass};
use gob_diagnostics::RemedyCommand;
use gob_git::{CommitOptions, RelPath, Repo};
use gob_lock::{Packet, PlanError, ReviewRefusal};
use grimble_bind::PRODUCT;
use grimble_bind::ack::{AckError, AckRequest, plan_ack};
use grimble_bind::grant_ack::{self, Pending};
use schemars::JsonSchema;
use serde::Serialize;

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
    /// Under `approve grants`: the digest of the pending grants and their sources (the review packet's
    /// fingerprint); empty when nothing is pending.
    pub digest: String,
    /// The reviewer agent that approved, when the approval is an agent's rather than a person's.
    pub reviewer_agent: Option<String>,
    /// The packet a reviewer reads, present on `--dry-run` when grants are pending.
    pub review_packet: Option<String>,
}

/// Acknowledge flows and symbols: record their digests in grimble.lock and commit it on the current branch.
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "ack",
    next = "check",
    topic = "connect",
    example = "ack <symref> --reason \"<why>\"",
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
pub(crate) fn bind_root(root: &Path) -> Result<grimble_bind::Binding, CliError> {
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
pub(crate) fn write_lock(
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

/// The digest of the pending grants, empty when none are pending.
// frob:ticket 01MA5KJZNKWY8V79RNCWAAFRKG
fn pending_digest(root: &Path, pending: &[Pending]) -> Result<String, CliError> {
    if pending.is_empty() {
        Ok(String::new())
    } else {
        target_digest(root, pending)
    }
}

/// A `[review]`-style refusal as a CLI refusal with its remedy.
fn review_refusal(r: ReviewRefusal) -> CliError {
    CliError::from(
        Refusal::new(
            r.code,
            RefusalClass::GuardNeedsAction,
            format!("{}: {}", r.code, r.message),
        )
        .with_remedy(r.remedy),
    )
}

/// What a reviewer's vote on a `grant-high` (tier `dual`) item is judged against: the base ref's
/// `[approval]` policy, its reviewer list and the reviewer about to vote.
// frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
#[derive(Debug, Clone)]
pub struct DualGate {
    /// `[approval]` at the base ref (distinct, floors, models of record).
    pub policy: gob_lock::Policy,
    /// `[evidence] reviewer_agents` at the base ref.
    pub listed: Vec<String>,
    /// The reviewer about to vote (`--reviewer`, else `[review] reviewer`).
    pub name: Option<String>,
}

impl DualGate {
    /// The gate for `j` in the repository at `root`.
    #[must_use]
    pub fn at_base(root: &Path, j: &Judged) -> Self {
        Self {
            policy: gob_review::approval_at_base(root),
            listed: gob_review::reviewers_at_base(root).names,
            name: j
                .reviewer
                .clone()
                .or_else(|| gob_review::review_at_base(root).reviewer),
        }
    }

    /// Why this reviewer may not vote on the `grant-high` item `p` now, or `Ok` when it may.
    ///
    /// # Errors
    ///
    /// `E-REVIEW-DUAL-UNREACHABLE` (the floor or the reviewer list rules a pair out) and
    /// `E-REVIEW-ESCALATED` (a reviewer rejected it: only a person decides) drop the item;
    /// `E-REVIEW-SAME-PRINCIPAL`, `-SAME-MODEL` and `-MODEL-UNKNOWN` (not a second opinion)
    /// refuse the whole run, in [`Self::second`].
    fn droppable(&self, p: &Pending) -> Result<(), ReviewRefusal> {
        gob_lock::dual_reachable(&self.policy, &self.listed)?;
        if p.dual == Some(gob_lock::DualStanding::Escalated) {
            return Err(ReviewRefusal::new(
                "E-REVIEW-ESCALATED",
                format!(
                    "{}: {} has a reviewer's rejection on record next to its approval (or alone); under tier `dual` a disagreement goes to a person",
                    p.node, p.name
                ),
                "a human attester runs `grimble approve grants --reason \"...\"`; another reviewer cannot outvote a rejection",
            ));
        }
        Ok(())
    }

    /// `E-REVIEW-SAME-*` unless this reviewer's vote is a second opinion to the votes `p` holds.
    fn second(&self, p: &Pending) -> Result<(), ReviewRefusal> {
        let Some(name) = &self.name else {
            return Ok(());
        };
        let next = gob_lock::Vote::reviewer(name, &self.policy, true);
        gob_lock::check_second(&p.votes, &next, &self.policy)
    }
}

/// Keep in `state.pending` what the reviewer of `gate` may vote on. A `grant-high` item (tier
/// `dual`) is reviewable when two listed reviewers could ever meet `dual` and no rejection stands on
/// it; the reviewer must then be a second opinion to any first approval (l9-l12.md slice L9b).
///
/// # Errors
///
/// The first reason when nothing is left, or a not-a-second-opinion refusal.
// frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
fn reviewable(state: &mut grant_ack::GrantState, gate: &DualGate) -> Result<(), CliError> {
    let mut dropped: Vec<(usize, ReviewRefusal)> = Vec::new();
    for (i, p) in state.pending.iter().enumerate().filter(|(_, p)| p.high()) {
        match gate.droppable(p) {
            Err(r) => dropped.push((i, r)),
            Ok(()) => gate.second(p).map_err(review_refusal)?,
        }
    }
    if dropped.len() == state.pending.len()
        && let Some((_, first)) = dropped.first()
    {
        return Err(review_refusal(first.clone()));
    }
    for (_, r) in &dropped {
        tracing::warn!(code = r.code, why = %r.message, "a grant-high item stays pending");
    }
    let drop: BTreeSet<usize> = dropped.iter().map(|(i, _)| *i).collect();
    let mut i = 0;
    state.pending.retain(|_| {
        i += 1;
        !drop.contains(&(i - 1))
    });
    Ok(())
}

/// Record a reviewer's rejection of the pending `grant-high` items as votes against (under tier
/// `dual` a rejection is sticky: only a person decides now), commit it, and return the refusal that
/// says so. The `review` items it covered are left as they were: nothing approves them.
// frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
fn record_rejection(
    root: &Path,
    state: &mut grant_ack::GrantState,
    g: &Granted,
    why: &str,
    reason: &str,
    at: &str,
) -> CliError {
    state.pending.retain(Pending::high);
    match commit_rejection(root, state, g, why, reason, at) {
        Ok(commit) => rejection_refusal(state, g, why, &commit),
        Err(e) => e,
    }
}

/// Write the votes against the pending `grant-high` items of `state` and commit them; the commit,
/// or `(not a repository)` outside git.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn commit_rejection(
    root: &Path,
    state: &grant_ack::GrantState,
    g: &Granted,
    why: &str,
    reason: &str,
    at: &str,
) -> Result<String, CliError> {
    let existing = grant_ack::load(root)
        .map_err(|e| CliError::Usage(e.to_string()))?
        .unwrap_or_default();
    let next = grant_ack::approve_with(
        state,
        &existing,
        ("", &g.who, &g.model),
        (&g.reviewed, &g.verdict),
        reason,
        at,
    );
    let message = format!(
        "review: {} rejected {} grant-high items (verdict {})\n\n{why}",
        g.who,
        state.pending.len(),
        g.verdict
    );
    let bytes = grant_ack::render(&next).into_bytes();
    let (commit, _) = write_lock(
        root,
        grant_ack::LEDGER_FILE,
        bytes,
        &verdict_files(Some(g)),
        &message,
    )?;
    Ok(commit.unwrap_or_else(|| "(not a repository)".to_owned()))
}

/// The refusal saying `g` rejected the pending `grant-high` items of `state` in `commit`; a
/// disagreement when one of them already holds an approval.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn rejection_refusal(
    state: &grant_ack::GrantState,
    g: &Granted,
    why: &str,
    commit: &str,
) -> CliError {
    let disagree = state
        .pending
        .iter()
        .any(|p| p.votes.iter().any(|v| v.approves));
    let code = if disagree {
        "E-REVIEW-DISAGREE"
    } else {
        "E-REVIEW-REJECTED"
    };
    review_refusal(ReviewRefusal::new(
        code,
        format!(
            "{} did not approve ({why}); under tier `dual` the rejection is recorded on {} grant-high items in {commit}{}, and nothing was approved",
            g.who,
            state.pending.len(),
            if disagree {
                " next to an earlier approval: the reviewers disagree"
            } else {
                ""
            }
        ),
        "fix what the reviewer found (a changed grant is a new subject), or a human attester runs `grimble approve grants --reason \"...\"`",
    ))
}

/// The commit message of a grants ack.
// frob:ticket 01MA5KJZNKWY8V79RNCWAAFRKG
fn grants_message(data: &AckData, reviewed: &str, reason: &str) -> String {
    match &data.reviewer_agent {
        Some(name) => format!(
            "ack: {} grants (reviewer agent {name}, reviewed {reviewed})\n\n{reason}",
            data.grants.len()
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

/// The listed attester running this command (the git user at a terminal).
fn person_at(root: &Path, presence: &Presence) -> Result<String, CliError> {
    let identity = Repo::discover(root)
        .ok()
        .and_then(|r| r.config_user())
        .map(|(_, email)| email);
    authorize(presence, identity.as_deref(), &grant_ack::attesters(root))
}

/// What the new rows carry: `(attester, reviewer, model)` and `(reviewed, verdict)`. A person's row
/// names the attester; a reviewer's row names `agent:NAME` as its `reviewer` and the model of record
/// the base ref gives it.
// frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
fn row_marks<'a>(
    granted: Option<&'a Granted>,
    who: &'a str,
) -> ((&'a str, &'a str, &'a str), (&'a str, &'a str)) {
    match granted {
        Some(g) => (
            ("", who, g.model.as_str()),
            (g.reviewed.as_str(), g.verdict.as_str()),
        ),
        None => ((who, "", ""), ("", "")),
    }
}

// frob:ticket 01M9N1MMYQ9B2SH1BY760HR8Z0
// frob:ticket 01MA0G55T476Y9B63SQ63D9BSC
// frob:ticket 01MA5PA7T19XJ3SNFMJD5E4PBF
/// Approve every pending grant under `root`: as the git user when `presence` is a listed attester,
/// or as a reviewer agent when `judged` is given (`--review`, `--reviewer`, `--verdict`): a row is
/// written only when [`judge_grants`] approves, and the verdict is stored beside the ledger.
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
    judged: Option<&Judged>,
    reason: &str,
    at: &str,
    dry_run: bool,
) -> Result<AckData, CliError> {
    let person = if dry_run || judged.is_some() {
        None
    } else {
        Some(person_at(root, presence)?)
    };
    let mut binding = bind_root(root)?;
    let gate = judged.map(|j| DualGate::at_base(root, j));
    if let Some(g) = gate.as_ref().filter(|_| !dry_run) {
        reviewable(&mut binding.grants, g)?;
    }
    let pending = &binding.grants.pending;
    let digest = pending_digest(root, pending)?;
    let mut granted = None;
    let who = match (person, judged) {
        (Some(p), _) => p,
        (None, _) if dry_run => "dry-run".to_owned(),
        (None, Some(j)) if pending.is_empty() => {
            return Err(CliError::Usage(format!(
                "nothing is pending, so {} has nothing to review",
                if j.review { "--review" } else { "--verdict" }
            )));
        }
        (None, Some(j)) => {
            let gate = gate
                .as_ref()
                .ok_or_else(|| CliError::internal("no dual gate"))?;
            let fresh = || {
                let mut b = bind_root(root)?;
                reviewable(&mut b.grants, gate)?;
                let d = pending_digest(root, &b.grants.pending)?;
                Ok((b.grants.pending, d))
            };
            let g = judge_grants(root, j, reason, pending, &digest, &fresh)?;
            if let Some(why) = &g.rejected {
                return Err(record_rejection(
                    root,
                    &mut binding.grants,
                    &g,
                    why,
                    reason,
                    at,
                ));
            }
            let who = g.who.clone();
            granted = Some(g);
            who
        }
        (None, None) => return Err(CliError::internal("no approver was resolved")),
    };
    let reviewer_agent = granted
        .as_ref()
        .map(|g| g.who.trim_start_matches(gob_lock::AGENT_PREFIX).to_owned())
        .filter(|_| !dry_run);
    let (who_row, (reviewed, verdict)) = row_marks(granted.as_ref(), &who);
    let existing = grant_ack::load(root)
        .map_err(|e| CliError::Usage(e.to_string()))?
        .unwrap_or_default();
    let next = grant_ack::approve_with(
        &binding.grants,
        &existing,
        who_row,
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
        review_packet: (dry_run && !pending.is_empty())
            .then(|| grant_packet(pending, &digest, reason).render()),
        digest,
        reviewer_agent,
    };
    let changed = next != existing;
    if !dry_run && changed {
        let message = grants_message(&data, reviewed, reason);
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
        help = "A flow (flow/NAME), a contract, a symref or a path; acking a flow pins the signatures of the units it crosses (FLOW021)"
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
            review_packet: None,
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

/// The digest of exactly what a reviewer is asked to approve: each pending grant and the bytes of
/// the source file it is stated in.
///
/// # Errors
///
/// An internal error when a source file cannot be read.
pub fn target_digest(root: &Path, pending: &[Pending]) -> Result<String, CliError> {
    let mut rows: Vec<String> = pending
        .iter()
        .map(|p| format!("{}\0{}\0{:?}\0{}", p.node, p.name, p.kind, p.site.0))
        .collect();
    rows.sort();
    let files: BTreeSet<&str> = pending.iter().map(|p| p.site.0.as_str()).collect();
    let mut hasher = blake3::Hasher::new();
    for r in &rows {
        hasher.update(r.as_bytes());
        hasher.update(b"\n");
    }
    for f in files {
        let bytes = std::fs::read(root.join(f)).map_err(CliError::internal)?;
        hasher.update(f.as_bytes());
        hasher.update(b"\0");
        hasher.update(&bytes);
    }
    Ok(hasher.finalize().to_hex().to_string())
}

/// `--review`, `--reviewer` and `--verdict` of `grimble approve grants`: the runner-judged path.
#[derive(Debug, Clone, Default)]
pub struct Judged {
    /// Launch the base ref's `[review] runner`.
    pub review: bool,
    /// The listed reviewer the verdict is from (default `[review] reviewer`).
    pub reviewer: Option<String>,
    /// A verdict document from an external reviewer.
    pub verdict_file: Option<PathBuf>,
}

/// What a judged approval records on each grant row.
#[derive(Debug, Clone)]
pub struct Granted {
    /// The principal (`agent:NAME`).
    pub who: String,
    /// The subject digest (`reviewed`).
    pub reviewed: String,
    /// The stored verdict's digest.
    pub verdict: String,
    /// The verdict documents to commit, by digest.
    pub docs: BTreeMap<String, String>,
    // frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
    /// The reviewer's model of record at the base ref (empty when it has none).
    pub model: String,
    /// Why the verdict did not approve, when it rejected or escalated a `grant-high` item; the
    /// marks then name the rejecting verdict, recorded as a vote against.
    pub rejected: Option<String>,
}

const KEY: &str = "grants";

/// The packet of the pending grants: one packet, class `grant`, fingerprinted by the target digest.
// frob:ticket 01MA5KJZNKWY8V79RNCWAAFRKG
#[must_use]
pub fn grant_packet(pending: &[Pending], digest: &str, reason: &str) -> Packet {
    let mut diff: Vec<String> = pending
        .iter()
        .map(|p| format!("{:?} {}: {} in {}", p.kind, p.node, p.name, p.site.0))
        .collect();
    diff.sort();
    Packet {
        class: "grant".to_owned(),
        subject: "pending grants".to_owned(),
        fingerprint: digest.to_owned(),
        claim: BTreeMap::from([("reason".to_owned(), reason.to_owned())]),
        derived: BTreeMap::from([("count".to_owned(), pending.len().to_string())]),
        diff: diff.join("\n"),
        history: Vec::new(),
        probes: Vec::new(),
    }
}

/// Judge the pending grants through the one review path of [`gob_review`], then recheck (`fresh`
/// re-binds and returns the current pending grants) that nothing moved while it was under review.
///
/// # Errors
///
/// An `E-REVIEW-*` refusal; nothing is written.
// frob:ticket 01MA5KJZNKWY8V79RNCWAAFRKG
pub fn judge_grants(
    root: &Path,
    j: &Judged,
    reason: &str,
    pending: &[Pending],
    digest: &str,
    fresh: &dyn Fn() -> Result<(Vec<Pending>, String), CliError>,
) -> Result<Granted, CliError> {
    let refuse = review_refusal;
    let cfg = gob_review::review_at_base(root);
    let reviewers = gob_review::reviewers_at_base(root);
    let files: BTreeSet<String> = pending.iter().map(|p| p.site.0.clone()).collect();
    let packets = BTreeMap::from([(KEY.to_owned(), grant_packet(pending, digest, reason))]);
    let req = gob_review::Request {
        root,
        name: j.reviewer.clone().or_else(|| cfg.reviewer.clone()),
        cfg: &cfg,
        listed: &reviewers.names,
        base_ref: reviewers.base_ref.as_deref(),
        review: j.review,
        verdict_file: j.verdict_file.as_deref(),
        reason: Some(reason),
        files: &files,
        extra_stock: &["grant", "grants"],
        keep_rejected: pending.iter().any(Pending::high),
    };
    let done = gob_review::review_packets(&req, &packets).map_err(refuse)?;
    let (now_pending, now_digest) = fresh()?;
    let now = BTreeMap::from([(
        KEY.to_owned(),
        grant_packet(&now_pending, &now_digest, reason).subject_digest(),
    )]);
    gob_review::recheck(&packets, &now).map_err(refuse)?;
    let rejected = done.rejected.get(KEY).cloned();
    let ((reviewed, verdict), why) = match rejected {
        Some((marks, why)) => (marks, Some(why)),
        None => (done.marks.get(KEY).cloned().unwrap_or_default(), None),
    };
    let model = req
        .name
        .as_deref()
        .and_then(|n| gob_lock::model_of(&gob_review::approval_at_base(root), n))
        .unwrap_or_default();
    Ok(Granted {
        who: done.principal,
        reviewed,
        verdict,
        docs: done.docs,
        model,
        rejected: why,
    })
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
