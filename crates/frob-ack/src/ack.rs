//! Recording acknowledgements in `frob.lock` and committing them.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

use gob_config::DriftTier;
use gob_git::{CommitOptions, RelPath, Repo};
use gob_lock::{
    Current, CurrentSymbol, FacetSet, LockFile, LockTarget, Plan, PlanOptions, file_name,
};
use gob_symbols::{SymbolRecord, Symref};

use crate::error::AckError;
use crate::inputs::{DocDirective, Inputs, PRODUCT, section_digest};
use crate::pins::is_topic_path;
use crate::{dual, review, tier};

/// What [`ack`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AckOutcome {
    /// Symrefs whose entry was added or changed, sorted.
    pub acked: Vec<String>,
    /// The commit that recorded `frob.lock`, when one was made.
    pub commit: Option<String>,
    /// The branch committed on.
    pub branch: Option<String>,
    /// The lock file path, repo-relative.
    pub lock_file: String,
    /// The reviewer principal recorded on the rows (`agent:NAME`), when there was one.
    pub reviewer: Option<String>,
    /// The review packet digest the rows record.
    pub digest: Option<String>,
    /// Working-tree tier downgrades that were ignored.
    pub downgrades: Vec<String>,
}

// frob:ticket 01MA2H8GBAKVQSYSFSZ8A4MSHB
/// Resolves `input` to records: a repo path means every symbol in the file, except that a
/// tutorial topic (or `doc:PATH`) is the file alone, one row per page.
fn resolve_target<'g>(inputs: &'g Inputs, input: &str) -> Result<Vec<&'g SymbolRecord>, AckError> {
    let whole_file = input.strip_prefix("doc:").filter(|p| !p.contains('#'));
    let input = whole_file.unwrap_or(input);
    if whole_file.is_some() || is_topic_path(input) {
        let file = Symref::file(input);
        return inputs
            .graph
            .get(&file)
            .map(|r| vec![r])
            .ok_or_else(|| AckError::Resolve {
                input: input.to_owned(),
                source: gob_symbols::ResolveError::NotFound(input.to_owned()),
            });
    }
    if !input.contains("::")
        && !input.contains('#')
        && inputs.graph.get(&Symref::file(input)).is_some()
    {
        let all: Vec<_> = inputs
            .graph
            .records()
            .filter(|r| r.symref.path() == input)
            .collect();
        tracing::debug!(
            path = input,
            symbols = all.len(),
            "path expanded to its symbols"
        );
        return Ok(all);
    }
    inputs
        .graph
        .resolve(input)
        .map(|r| vec![r])
        .map_err(|source| AckError::Resolve {
            input: input.to_owned(),
            source,
        })
}

/// What `--all` adds beyond the lock's own entries: every symbol a `frob:doc` binding names.
fn doc_bound(inputs: &Inputs) -> impl Iterator<Item = &SymbolRecord> {
    inputs
        .docs
        .iter()
        .filter_map(|d| inputs.graph.get(&d.symbol))
}

/// The `frob:doc` directives of `inputs` grouped by the symbol they bind, so one ack does not
/// rescan every directive for every symbol it looks at.
pub(crate) fn bindings_by_symbol(inputs: &Inputs) -> HashMap<&Symref, Vec<&DocDirective>> {
    let mut by: HashMap<&Symref, Vec<&DocDirective>> = HashMap::new();
    for d in &inputs.docs {
        by.entry(&d.symbol).or_default().push(d);
    }
    by
}

/// The ack-relevant state of `rec` now: facets and bound doc section digests.
pub(crate) fn current_of(
    inputs: &Inputs,
    bindings: &HashMap<&Symref, Vec<&DocDirective>>,
    rec: &SymbolRecord,
) -> CurrentSymbol {
    let d = &rec.digests;
    let targets = bindings
        .get(&rec.symref)
        .into_iter()
        .flatten()
        .filter_map(|b| {
            inputs.graph.get(&b.target).map(|t| LockTarget {
                target: b.target.to_string(),
                digest: section_digest(&t.digests).to_string(),
            })
        })
        .collect();
    CurrentSymbol {
        identity: None,
        facets: FacetSet {
            sig: d.sig.to_string(),
            body: d.body.to_string(),
            doc: d.doc.to_string(),
            attr: d.attr.to_string(),
            contract: d.contract.to_string(),
        },
        targets,
    }
}

/// `Name <email>` from git config, else `unknown`.
fn actor_of(repo: Option<&Repo>) -> String {
    repo.and_then(Repo::config_user)
        .map_or_else(|| "unknown".to_owned(), |(n, e)| format!("{n} <{e}>"))
}

// frob:ticket 01MA5DE7VZ6XPRTG5Q2SYJ016Y
/// How an ack is reviewed: who vouches for it and which base ref fixes the tiers.
#[derive(Debug, Clone, Default)]
pub struct AckOptions {
    // frob:ticket 01MA5KJZNKWY8V79RNCWAAFRKG
    /// `--review`: launch the base ref's `[review] runner` and record its approving verdict.
    pub review: bool,
    /// `--reviewer`: the listed reviewer the verdict is from (default `[review] reviewer`).
    pub reviewer: Option<String>,
    /// `--verdict`: a verdict document from an external reviewer, judged like the runner's.
    pub verdict_file: Option<std::path::PathBuf>,
    /// `--base-ref`: the ref whose `frob.toml` floors the tiers (default `[check] base`).
    pub base_ref: Option<String>,
    /// Refuse an ack whose tier the reviewer flags do not meet (false for a dry run).
    pub enforce: bool,
    // frob:ticket 01MA2Z3E50NFKXH6Y9Q6P66K5V
    /// `--ticket`: the ledger ticket (a full ULID) recorded on every row written; DRIFT007 judges its standing.
    pub ticket: Option<String>,
    /// The batch id recorded on every row written by one `--reviewed-set` ack.
    pub batch: Option<String>,
}

/// A planned ack with what a reviewer needs to read before approving it.
#[derive(Debug, Clone)]
pub struct AckPlan {
    /// The new lock and the keys it changes.
    pub plan: Plan,
    /// The digest of the review packets a reviewer reads (`--dry-run --json` `data.review_packet`); `None` when nothing needs writing.
    pub digest: Option<String>,
    /// The rendered review packets, one per key to write.
    pub packet: Option<String>,
    /// The principal recorded on the rows, when a reviewer was authorized.
    pub reviewer: Option<String>,
    /// Verdict documents to commit beside the lock, by digest.
    pub verdicts: BTreeMap<String, String>,
    /// Working-tree tier downgrades that were ignored.
    pub downgrades: Vec<String>,
}

impl AckOptions {
    /// Whether the runner-judged path (`--review` or `--verdict`) was asked for.
    fn judged(&self) -> bool {
        self.review || self.verdict_file.is_some()
    }
}

fn tier_refusal(code: &'static str, message: String, remedy: &str) -> AckError {
    AckError::Tier {
        code,
        message,
        remedy: remedy.to_owned(),
    }
}

/// The reviewer principal for `work` after the tier checks (`None` for a self-ack).
///
/// Without `opts.enforce` nothing is refused: a named reviewer is shown as it would be recorded.
/// An enforced ack of a row that needs `review` is refused unless it is judged (`--review` or
/// `--reviewer NAME --verdict FILE`); the verdict path itself is [`review::run_reviews`].
// frob:ticket 01MA5PA7T19XJ3SNFMJD5E4PBF
fn reviewer_for(
    policy: &tier::Policy,
    opts: &AckOptions,
    work: &BTreeSet<String>,
) -> Result<Option<String>, AckError> {
    if opts.enforce && !work.is_empty() {
        let strict = |k: &String| policy.tier(tier::class_of(k));
        // frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
        if let Some(k) = work.iter().find(|k| strict(k) == DriftTier::Human) {
            return Err(tier_refusal(
                "E-ACK-TIER-UNSUPPORTED",
                format!(
                    "`{k}` is class `{}` at tier `human`, which `frob ack` cannot satisfy: a lock row records reviewer verdicts and no human attestation",
                    tier::class_of(k),
                ),
                "approve it through the approvals ledger (`frob approve`), or ask the owner to set the tier to `dual` or `review` on the base branch",
            ));
        }
        if !opts.judged()
            && let Some(k) = work.iter().find(|k| strict(k) >= DriftTier::Review)
        {
            return Err(tier_refusal(
                "E-ACK-TIER",
                format!(
                    "`{k}` is class `{}` at tier `{}`: a self-ack does not meet it, and a reviewer agent must approve{}",
                    tier::class_of(k),
                    strict(k).as_str(),
                    if policy.downgrades.is_empty() {
                        ""
                    } else {
                        " (a lower tier in the working tree frob.toml is ignored)"
                    }
                ),
                "rerun with --review (the base ref's [review] runner), or --reviewer NAME --verdict FILE with a verdict from a listed reviewer, and --reason TEXT",
            ));
        }
    }
    Ok(opts
        .judged()
        .then(|| review::reviewer_name(policy, opts))
        .flatten()
        .map(|n| format!("{}{n}", tier::AGENT_PREFIX)))
}

// frob:ticket 01MA2Z3E50NFKXH6Y9Q6P66K5V
/// Whether `id` is a full ULID: 26 Crockford base32 characters.
pub(crate) fn is_ticket_id(id: &str) -> bool {
    id.len() == 26
        && id
            .bytes()
            .all(|b| b"0123456789ABCDEFGHJKMNPQRSTVWXYZ".contains(&b))
}

// frob:ticket 01MA2Z3E50NFKXH6Y9Q6P66K5V
/// `id` trimmed, when it is a full ULID (26 Crockford base32 characters), else a usage error.
fn valid_ticket(id: &str) -> Result<String, AckError> {
    let id = id.trim().to_ascii_uppercase();
    if is_ticket_id(&id) {
        Ok(id)
    } else {
        Err(AckError::Usage(format!(
            "--ticket `{id}` is not a full ticket id (26 characters, as `frob ticket show` prints)"
        )))
    }
}

// frob:ticket 01MA2Z3E50NFKXH6Y9Q6P66K5V
/// Refuses to re-ack a revoked row of `acked` unless the ack is judged by a reviewer or the class
/// now demands a higher tier than the row stood at when it was revoked.
fn refuse_revoked(
    policy: &tier::Policy,
    opts: &AckOptions,
    acked: &[String],
    lock: &LockFile,
) -> Result<(), AckError> {
    if opts.judged() {
        return Ok(());
    }
    for k in acked {
        let Some(rev) = lock.entries.get(k).and_then(|e| e.revoked.as_ref()) else {
            continue;
        };
        let now = policy.tier(tier::class_of(k));
        let was = gob_lock::Tier::parse(&rev.tier).unwrap_or(gob_lock::Tier::None);
        if now <= was {
            return Err(tier_refusal(
                "E-ACK-REVOKED",
                format!(
                    "`{k}` was revoked by {} on {} ({}); a self-ack does not undo that",
                    rev.by, rev.at, rev.reason
                ),
                "re-ack it through a reviewer (--review, or --reviewer NAME --verdict FILE), or raise the class's tier on the base branch",
            ));
        }
    }
    Ok(())
}

/// The subject digest of each of `keys` as the tree stands now (the recheck after a review).
// frob:ticket 01MA5KJZNKWY8V79RNCWAAFRKG
fn subject_digests(
    root: &Path,
    keys: &BTreeSet<String>,
    reason: Option<&str>,
) -> Result<BTreeMap<String, String>, AckError> {
    let inputs = Inputs::collect(root)?;
    let bindings = bindings_by_symbol(&inputs);
    let mut out = BTreeMap::new();
    for k in keys {
        if let Some(rec) = Symref::parse(k).ok().and_then(|s| inputs.graph.get(&s)) {
            let cur = current_of(&inputs, &bindings, rec);
            let p = review::packet(k, &cur, inputs.lock.entries.get(k), "", reason);
            out.insert(k.clone(), p.subject_digest());
        }
    }
    Ok(out)
}

/// The rows an ack must write: what the plain plan changes, and selected rows whose recorded
/// approval does not meet their class tier (a self-ack under `review`, a forged reviewer, the one
/// reviewer of a `dual` row).
fn rows_to_write(
    root: &Path,
    policy: &tier::Policy,
    plain: &Plan,
    keys: &[String],
    lock: &LockFile,
) -> BTreeSet<String> {
    let mut work: BTreeSet<String> = plain.acked.iter().cloned().collect();
    for k in keys {
        let tier = policy.tier(tier::class_of(k));
        if let Some(row) = lock.entries.get(k)
            && tier::row_meets_tier(
                row,
                tier,
                &policy.reviewer_agents,
                policy.review.require_verdict,
                &policy.approval,
                &tier::reader(root),
            )
            .is_err()
        {
            work.insert(k.clone());
        }
    }
    work
}

/// Works out the new lock for an ack without writing anything or checking reviewers.
///
/// # Errors
///
/// As [`plan_ack_with`].
pub fn plan_ack(
    root: &Path,
    targets: &[String],
    all: bool,
    reason: Option<&str>,
    at: gob_time::Stamp,
) -> Result<Plan, AckError> {
    Ok(plan_ack_with(root, targets, all, reason, at, &AckOptions::default())?.plan)
}

/// Works out the new lock for an ack and, when `opts.enforce`, refuses what the class tiers forbid.
///
/// Resolution (symrefs, paths, `--all` doc bindings) happens here; the decision is
/// [`gob_lock::plan`]. A row of a class whose tier is `review` or above is written only when a
/// listed reviewer's approving verdict (`--review`, `--verdict`) is judged and the reviewer is no author of the change.
///
/// # Errors
///
/// [`AckError::Resolve`] for a target that matches no (or several) symbols,
/// [`AckError::Plan`] for an empty selection or a stale lock that `--all --reason` has not
/// migrated, [`AckError::Tier`] / [`AckError::Config`] for a refused review, plus input collection errors.
// frob:ticket 01MAHCT7DW41TZ6TQED734A3N3
pub fn plan_ack_with(
    root: &Path,
    targets: &[String],
    all: bool,
    reason: Option<&str>,
    at: gob_time::Stamp,
    opts: &AckOptions,
) -> Result<AckPlan, AckError> {
    let inputs = Inputs::collect(root)?;
    let mut selected: Vec<&SymbolRecord> = Vec::new();
    for t in targets {
        selected.extend(resolve_target(&inputs, t)?);
    }
    if all {
        selected.extend(doc_bound(&inputs));
    }
    let bindings = bindings_by_symbol(&inputs);
    let mut current = Current::default();
    let lock_known = inputs
        .lock
        .entries
        .keys()
        .filter_map(|k| Symref::parse(k).ok())
        .filter_map(|s| inputs.graph.get(&s));
    for rec in selected.iter().copied().chain(lock_known) {
        current
            .symbols
            .insert(rec.symref.to_string(), current_of(&inputs, &bindings, rec));
    }
    let keys: Vec<String> = selected
        .iter()
        .map(|r| r.symref.to_string())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let repo = Repo::discover(root).ok();
    let ticket = opts.ticket.as_deref().map(valid_ticket).transpose()?;
    let mut options = PlanOptions {
        actor: actor_of(repo.as_ref()),
        at: at.precise(),
        reason: reason.map(str::to_owned),
        all,
        ticket,
        batch: opts.batch.clone(),
        ..PlanOptions::default()
    };
    let plain = gob_lock::plan(&inputs.lock, &current, &keys, &options)?;
    let policy = tier::policy(root, opts.base_ref.as_deref())?;
    if opts.enforce {
        refuse_revoked(&policy, opts, &plain.acked, &inputs.lock)?;
    }
    let downgrades: Vec<String> = policy
        .downgrades
        .iter()
        .map(tier::Downgrade::describe)
        .collect();
    let work = rows_to_write(root, &policy, &plain, &keys, &inputs.lock);
    let mut packets = BTreeMap::new();
    for k in &work {
        if let Some(cur) = current.symbols.get(k) {
            let tier = policy.tier(tier::class_of(k)).as_str();
            packets.insert(
                k.clone(),
                review::packet(k, cur, inputs.lock.entries.get(k), tier, reason),
            );
        }
    }
    let digest = (!packets.is_empty()).then(|| review::selection_digest(&packets));
    let packet = (!packets.is_empty()).then(|| review::render_all(&packets));
    let mut reviewer = reviewer_for(&policy, opts, &work)?;
    let seconds = dual::gate(&policy, opts, &work, &inputs.lock, &current.symbols, root)?;
    let mut verdicts = BTreeMap::new();
    if opts.judged() && opts.enforce && !packets.is_empty() {
        let files = review::files_under_review(&work, &current.symbols);
        let fresh = || subject_digests(root, &work, reason);
        let done = review::run_reviews(root, &policy, opts, &packets, &files, reason, &fresh)
            .map_err(|e| dual::disagree(e, &seconds))?;
        reviewer = Some(done.principal);
        options.marks = done.marks;
        verdicts = done.docs;
    }
    let planned = if let (Some(r), Some(d)) = (reviewer.clone(), digest.clone()) {
        options.reviewer = Some(r);
        options.reviewed = Some(d);
        let mut p = gob_lock::plan(&inputs.lock, &current, &keys, &options)?;
        dual::stack(&mut p, &inputs.lock, &seconds);
        p
    } else {
        plain
    };
    Ok(AckPlan {
        plan: planned,
        digest,
        packet,
        reviewer,
        verdicts,
        downgrades,
    })
}

/// Acks `targets` (symrefs or paths) and/or everything tracked (`all`), then commits `frob.lock`
/// on the current branch with the message `ack: <n> symbols`.
///
/// `root` is the work tree root. Outside a git repository the lock is only
/// written to disk. Nothing is written when every digest is already acked.
///
/// # Errors
///
/// As [`plan_ack`], plus [`AckError::DetachedHead`], [`AckError::Lock`] and git failures
/// (local edits to `frob.lock`, a lost compare-and-swap, no identity).
pub fn ack(
    root: &Path,
    targets: &[String],
    all: bool,
    reason: Option<&str>,
    at: gob_time::Stamp,
) -> Result<AckOutcome, AckError> {
    ack_with(
        root,
        targets,
        all,
        reason,
        at,
        &AckOptions {
            enforce: true,
            ..AckOptions::default()
        },
    )
}

/// The commit message of an ack: the count, the reason, and the review trailers when reviewed.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn ack_message(reason: Option<&str>, out: &AckOutcome) -> String {
    let mut message = match reason {
        Some(r) => format!("ack: {} symbols\n\n{r}", out.acked.len()),
        None => format!("ack: {} symbols", out.acked.len()),
    };
    if let (Some(r), Some(d)) = (&out.reviewer, &out.digest) {
        message = format!("{message}\n\nReviewed-by: {r}\nReviewed-digest: {d}");
    }
    message
}

/// What an ack writes: the lock, the verdict documents and, in a repository, the commit message.
struct Written<'a> {
    lock_file: &'a str,
    lock: &'a LockFile,
    verdicts: &'a BTreeMap<String, String>,
    message: &'a str,
}

/// Commit what `w` names in `repo`, or write it to disk when `root` is no repository; the branch
/// and commit id when committed.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn record_ack(
    root: &Path,
    repo: Result<Repo, gob_git::GitError>,
    w: &Written<'_>,
) -> Result<Option<(String, String)>, AckError> {
    match repo {
        Ok(repo) => commit_ack(&repo, w).map(Some),
        Err(err) => {
            tracing::warn!(%err, "not a git repository; frob.lock written but not committed");
            save_ack(root, w).map(|()| None)
        }
    }
}

/// Commit the lock and the verdict documents on the current branch; the branch and the commit id.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn commit_ack(repo: &Repo, w: &Written<'_>) -> Result<(String, String), AckError> {
    let branch = repo.current_branch()?.ok_or(AckError::DetachedHead)?;
    let bytes = w.lock.to_toml()?.into_bytes();
    let mut files = vec![(RelPath::new(w.lock_file)?, Some(bytes))];
    for (d, doc) in w.verdicts {
        files.push((
            RelPath::new(gob_review::verdict_path(d))?,
            Some(doc.clone().into_bytes()),
        ));
    }
    let done = repo.commit_paths(&branch, &files, w.message, &CommitOptions::default())?;
    tracing::info!(%branch, commit = %done.oid, "frob.lock committed");
    Ok((branch, done.oid.to_string()))
}

/// Write the lock and the verdict documents under `root` without committing (no repository).
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn save_ack(root: &Path, w: &Written<'_>) -> Result<(), AckError> {
    w.lock.save(&root.join(w.lock_file))?;
    let dir = root.join(gob_review::VERDICT_DIR);
    for (d, doc) in w.verdicts {
        std::fs::create_dir_all(&dir).map_err(|source| AckError::Io {
            path: dir.clone(),
            source,
        })?;
        let path = root.join(gob_review::verdict_path(d));
        std::fs::write(&path, doc).map_err(|source| AckError::Io { path, source })?;
    }
    Ok(())
}

/// [`ack`] with a reviewer agent and base ref (`opts.enforce` is forced on).
///
/// # Errors
///
/// As [`ack`] and [`plan_ack_with`].
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
pub fn ack_with(
    root: &Path,
    targets: &[String],
    all: bool,
    reason: Option<&str>,
    at: gob_time::Stamp,
    opts: &AckOptions,
) -> Result<AckOutcome, AckError> {
    let opts = AckOptions {
        enforce: true,
        ..opts.clone()
    };
    let planned = plan_ack_with(root, targets, all, reason, at, &opts)?;
    let (plan, reviewer, digest, downgrades, verdicts) = (
        planned.plan,
        planned.reviewer,
        planned.digest,
        planned.downgrades,
        planned.verdicts,
    );
    let lock_file = file_name(PRODUCT);
    let mut out = AckOutcome {
        acked: plan.acked,
        commit: None,
        branch: None,
        lock_file: lock_file.clone(),
        reviewer,
        digest,
        downgrades,
    };
    if out.acked.is_empty() {
        return Ok(out);
    }
    let message = ack_message(reason, &out);
    let written = Written {
        lock_file: &lock_file,
        lock: &plan.lock,
        verdicts: &verdicts,
        message: &message,
    };
    let committed = record_ack(root, Repo::discover(root), &written)?;
    if let Some((branch, oid)) = committed {
        out.commit = Some(oid);
        out.branch = Some(branch);
    }
    Ok(out)
}

// frob:ticket 01MA2Z3E50NFKXH6Y9Q6P66K5V
/// Revokes the approval recorded on lock row `key` (`frob ack --revoke KEY --reason TEXT`): the row
/// stays, marked revoked with who, when, why and the tier it stood at, and DRIFT005 reports it
/// until a reviewer or a higher tier re-acks it. A row already revoked is left as it is.
///
/// Nothing is written when `dry_run`.
///
/// # Errors
///
/// [`AckError::Usage`] for an empty reason, a stale lock or a key with no row, plus config, lock and
/// git errors.
pub fn revoke_with(
    root: &Path,
    key: &str,
    reason: &str,
    at: gob_time::Stamp,
    opts: &AckOptions,
    dry_run: bool,
) -> Result<AckOutcome, AckError> {
    if reason.trim().is_empty() {
        return Err(AckError::Usage(
            "--revoke needs --reason TEXT saying why the approval no longer stands".to_owned(),
        ));
    }
    let lock_file = file_name(PRODUCT);
    let mut lock = LockFile::load(&root.join(&lock_file))?;
    if lock.is_stale() {
        return Err(AckError::Usage(
            "frob.lock is stale; migrate it with `frob ack --all --reason TEXT` first".to_owned(),
        ));
    }
    let policy = tier::policy(root, opts.base_ref.as_deref())?;
    let repo = Repo::discover(root);
    let by = actor_of(repo.as_ref().ok());
    let entry = lock.entries.get_mut(key).ok_or_else(|| {
        AckError::Usage(format!(
            "`{key}` has no row in {lock_file}, so there is nothing to revoke"
        ))
    })?;
    let mut out = AckOutcome {
        acked: Vec::new(),
        commit: None,
        branch: None,
        lock_file: lock_file.clone(),
        reviewer: None,
        digest: None,
        downgrades: policy
            .downgrades
            .iter()
            .map(tier::Downgrade::describe)
            .collect(),
    };
    if entry.revoked.is_some() {
        return Ok(out);
    }
    entry.revoked = Some(gob_lock::Revocation {
        by,
        at: at.precise(),
        reason: reason.to_owned(),
        tier: policy.tier(tier::class_of(key)).as_str().to_owned(),
    });
    out.acked.push(key.to_owned());
    if dry_run {
        return Ok(out);
    }
    let message = format!("revoke: {key}\n\n{reason}");
    let written = Written {
        lock_file: &lock_file,
        lock: &lock,
        verdicts: &BTreeMap::new(),
        message: &message,
    };
    if let Some((branch, oid)) = record_ack(root, repo, &written)? {
        out.commit = Some(oid);
        out.branch = Some(branch);
    }
    Ok(out)
}
