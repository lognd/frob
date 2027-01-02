//! A reviewed waiver: an independent verdict on `--no-regression` and `--no-evidence`
//! (`evidence-classes.md` section 3.2, checks W1 and W2).
//!
//! A ticket whose type is in `[pm.evidence] waiver_review` (default bug, incident, security) closes
//! under a waiver only after a listed reviewer agent, never an author of the ticket's files, judged
//! it through `frob ticket evidence waive`: the one review path of [`gob_review::review_packets`],
//! packet class `waiver`, tier `review`. A waiver is never self-approved. The verdict is stored as an
//! `evidence-bypass` event with scope `regression-review` or `evidence-review`; the close checks it
//! again against the base ref's reviewer list and the waiver it is about to use.

// frob:ticket 01MAMTBRC743WJYJW76RB1K4R0

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use frob_ledger::event::EventBody;
use frob_ledger::guards::GuardFailure;
use frob_ledger::model::TicketType;
use frob_ledger::{Ledger, TicketId};
use frob_pm::PmConfig;
use gob_lock::Packet;

use crate::commit::{Changes, of_ticket};
use crate::error::{EvidenceError, Result};
use crate::workspace::Workspace;

/// Waiver scope of `--no-regression`.
pub const SCOPE_REGRESSION: &str = "regression";
/// Waiver scope of `--no-evidence`.
pub const SCOPE_EVIDENCE: &str = "evidence";
/// Stable code of a waiver on a reviewed type that no reviewer agent judged (W2).
pub const CODE_UNREVIEWED: &str = "E-DONE-WAIVER-UNREVIEWED";
/// Stable code of a waiver reason that says nothing (W1).
pub const CODE_REASON: &str = "E-EVIDENCE-WAIVER-REASON";

/// What a waiver claims: the scope it excuses, the kind it names (regression only) and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Claim {
    /// [`SCOPE_REGRESSION`] or [`SCOPE_EVIDENCE`].
    pub scope: String,
    /// The `--no-regression` kind; empty for an evidence waiver.
    pub kind: String,
    /// The reason given.
    pub reason: String,
}

impl Claim {
    // frob:ticket 01MAMTBRC743WJYJW76RB1K4R0
    /// The claim of a waiver, `kind` absent for the evidence scope.
    pub fn new(scope: &str, kind: Option<&str>, reason: &str) -> Self {
        Self {
            scope: scope.to_owned(),
            kind: kind.unwrap_or_default().to_owned(),
            reason: reason.trim().to_owned(),
        }
    }

    // frob:ticket 01MAMTBRC743WJYJW76RB1K4R0
    /// The scope the verdict event carries.
    fn review_scope(&self) -> String {
        format!("{}-review", self.scope)
    }

    // frob:ticket 01MAMTBRC743WJYJW76RB1K4R0
    /// The digest a verdict covers: ticket, scope, kind and reason, nothing the diff can move.
    pub fn subject(&self, id: TicketId) -> String {
        let mut h = blake3::Hasher::new();
        for part in [&id.to_string(), &self.scope, &self.kind, &self.reason] {
            h.update(part.as_bytes());
            h.update(b"\0");
        }
        h.finalize().to_hex().to_string()
    }

    // frob:ticket 01MAMTBRC743WJYJW76RB1K4R0
    /// The `ticket evidence waive` command that reviews this claim.
    pub fn command(&self, handle: &str) -> String {
        let kind = if self.kind.is_empty() {
            String::new()
        } else {
            format!(" --kind {}", self.kind)
        };
        format!(
            "frob ticket evidence waive {handle} --scope {}{kind} --reason \"<why>\" --review",
            self.scope
        )
    }
}

// frob:ticket 01MAMTBRC743WJYJW76RB1K4R0
/// W1: `E-EVIDENCE-WAIVER-REASON` unless the reason passes the review-reason check (at least 20 characters, three words that are not stock phrases).
///
/// # Errors
///
/// The message and remedy of the refusal; the verb wraps them as an error and the close as a guard failure.
pub fn check_reason(reason: &str) -> std::result::Result<(), (String, String)> {
    gob_lock::check_reason(Some(reason), &["waiver", "waive", "waived"]).map_err(|r| {
        (
            format!(
                "the waiver reason is too thin to review: {}",
                r.message.trim_start_matches("a reviewed approval needs ")
            ),
            "say what is not testable and what was done instead (a manual repro, a CI run URL, a monitor), in your own words".to_owned(),
        )
    })
}

// frob:ticket 01MAMTBRC743WJYJW76RB1K4R0
fn reason_error(message: String, remedy: String) -> EvidenceError {
    EvidenceError::Regression {
        code: CODE_REASON,
        message,
        remedy,
    }
}

/// One verdict on a waiver, as the ledger holds it.
#[derive(Debug, Clone)]
struct Verdict {
    claim: Claim,
    reviewer: String,
    subject: String,
    document: String,
}

// frob:ticket 01MAMTBRC743WJYJW76RB1K4R0
/// The verdicts of ticket `id` at the ledger tip, in fold order.
fn verdicts(ledger: &Ledger, id: TicketId) -> Result<Vec<Verdict>> {
    let mut out = Vec::new();
    for event in ledger.events(id)? {
        let EventBody::EvidenceBypass(d) = &event.body else {
            continue;
        };
        let Some(scope) = d.scope.as_deref().and_then(|s| s.strip_suffix("-review")) else {
            continue;
        };
        let (Some(reviewer), Some(subject), Some(document)) = (&d.reviewer, &d.subject, &d.verdict)
        else {
            continue;
        };
        out.push(Verdict {
            claim: Claim::new(scope, d.waiver.as_deref(), &d.reason),
            reviewer: reviewer.clone(),
            subject: subject.clone(),
            document: document.clone(),
        });
    }
    Ok(out)
}

/// What a close needs to judge the waivers it is about to use. Loading reads only the ledger; the base ref is opened when a waiver is actually used.
#[derive(Debug, Clone)]
pub struct Policy {
    id: TicketId,
    ty: TicketType,
    handle: String,
    root: PathBuf,
    base: String,
    local: Vec<TicketType>,
    verdicts: Vec<Verdict>,
}

impl Policy {
    // frob:ticket 01MAMTBRC743WJYJW76RB1K4R0
    /// The policy for ticket `id` of type `ty`: its verdict events from the ledger; `waiver_review` and the reviewers are read from the base ref on use.
    ///
    /// # Errors
    ///
    /// Ledger failures reading the events.
    pub fn load(
        ledger: &Ledger,
        id: TicketId,
        root: &Path,
        (ty, handle): (TicketType, &str),
        local: &PmConfig,
    ) -> Result<Self> {
        Ok(Self {
            id,
            ty,
            handle: handle.to_owned(),
            root: root.to_path_buf(),
            base: ledger.config().ref_name.clone(),
            local: local.evidence.waiver_review.clone(),
            verdicts: verdicts(ledger, id)?,
        })
    }

    // frob:ticket 01MAMTBRC743WJYJW76RB1K4R0
    /// W1 and W2 for a waiver this close uses: its reason is substantive and a reviewer agent judged exactly this claim.
    ///
    /// # Errors
    ///
    /// The guard failure to refuse the close with.
    pub fn check_used(&self, claim: &Claim) -> std::result::Result<(), GuardFailure> {
        if !waiver_review_types(&self.root, &self.base, &self.local).contains(&self.ty) {
            return Ok(());
        }
        if let Err((message, remedy)) = check_reason(&claim.reason) {
            return Err(GuardFailure {
                code: CODE_REASON.to_owned(),
                message: format!("{} cannot waive `{}`: {message}", self.handle, claim.scope),
                remedy: Some(remedy),
            });
        }
        let listed = gob_review::reviewers_at_base(&self.root).names;
        if self
            .verdicts
            .iter()
            .any(|v| &v.claim == claim && stands(v, self.id, &listed))
        {
            tracing::info!(handle = %self.handle, scope = %claim.scope, "waiver has a standing verdict");
            return Ok(());
        }
        Err(self.unreviewed(claim))
    }

    // frob:ticket 01MAMTBRC743WJYJW76RB1K4R0
    fn unreviewed(&self, claim: &Claim) -> GuardFailure {
        GuardFailure {
            code: CODE_UNREVIEWED.to_owned(),
            message: format!(
                "{} needs an independent verdict on its `{}` waiver (`[pm.evidence] waiver_review` lists its type): no listed reviewer agent has judged this scope, kind and reason, or the verdict no longer stands (reviewer unlisted at the base ref)",
                self.handle, claim.scope
            ),
            remedy: Some(format!(
                "ask a reviewer agent that did not write the change to run `{}` with exactly this reason (listed in [evidence] reviewer_agents at the base ref; you cannot approve your own waiver), then retry the close; or fix the work instead of waiving it",
                claim.command(&self.handle)
            )),
        }
    }
}

// frob:ticket 01MAMTBRC743WJYJW76RB1K4R0
/// Whether a verdict still stands: its reviewer is listed now and its subject is the digest of the claim it names.
fn stands(v: &Verdict, id: TicketId, listed: &[String]) -> bool {
    let name = v
        .reviewer
        .strip_prefix(gob_lock::AGENT_PREFIX)
        .unwrap_or("");
    let ok = listed.iter().any(|n| n == name)
        && v.subject == v.claim.subject(id)
        && !v.document.trim().is_empty();
    tracing::debug!(reviewer = %v.reviewer, scope = %v.claim.scope, ok, "waiver verdict re-verified");
    ok
}

// frob:ticket 01MAMTBRC743WJYJW76RB1K4R0
/// `[pm.evidence] waiver_review` from the base ref's `frob.toml`, else the working copy's.
pub(crate) fn waiver_review_types(
    root: &Path,
    base: &str,
    local: &[TicketType],
) -> Vec<TicketType> {
    match PmConfig::load_repo_wide(root, base) {
        Ok(wide) => wide.evidence.waiver_review,
        Err(e) => {
            tracing::debug!(error = %e, "base-ref [pm.evidence] unreadable; using the working copy");
            local.to_vec()
        }
    }
}

/// What the reviewer is asked to judge.
#[derive(Debug, Clone, Copy)]
pub struct Ask<'a> {
    /// The ticket's handle.
    pub handle: &'a str,
    /// The waiver.
    pub claim: &'a Claim,
    /// `--reviewer NAME`, else the base ref's `[review] reviewer`.
    pub reviewer: Option<&'a str>,
    /// `--verdict FILE`: one verdict instead of the configured runner.
    pub verdict_file: Option<&'a Path>,
}

/// A recorded verdict.
#[derive(Debug, Clone)]
pub struct Recorded {
    /// The ledger event.
    pub event: String,
    /// The ledger commit holding it.
    pub commit: String,
    /// The reviewer, as `agent:NAME`.
    pub reviewer: String,
}

// frob:ticket 01MAMTBRC743WJYJW76RB1K4R0
/// The packet the reviewer reads: the waiver as quoted author data and the ticket's base diff.
fn packet(id: TicketId, ask: &Ask<'_>, changes: &Changes) -> Packet {
    let mut fingerprint = blake3::Hasher::new();
    fingerprint.update(ask.claim.subject(id).as_bytes());
    fingerprint.update(b"\0");
    fingerprint.update(changes.diff.as_bytes());
    Packet {
        class: "waiver".to_owned(),
        subject: format!("ticket {id} waiver {}", ask.claim.scope),
        fingerprint: fingerprint.finalize().to_hex().to_string(),
        claim: BTreeMap::from([
            ("scope".to_owned(), ask.claim.scope.clone()),
            ("kind".to_owned(), ask.claim.kind.clone()),
            ("reason".to_owned(), ask.claim.reason.clone()),
        ]),
        derived: BTreeMap::from([
            ("ticket".to_owned(), ask.handle.to_owned()),
            ("commits".to_owned(), changes.commits.join(" ")),
        ]),
        diff: changes.diff.clone(),
        history: Vec::new(),
        probes: Vec::new(),
    }
}

// frob:ticket 01MAMTBRC743WJYJW76RB1K4R0
fn refused(r: gob_lock::ReviewRefusal) -> EvidenceError {
    EvidenceError::Review {
        code: r.code,
        message: r.message,
        remedy: r.remedy,
    }
}

// frob:ticket 01MBAGQFYMXX6WD8404GM1R757
/// The reviewer asked: `--reviewer NAME`, else the base ref's `[review] reviewer`.
fn reviewer_name(ask: &Ask<'_>, cfg: &gob_review::ReviewConfig) -> Option<String> {
    ask.reviewer
        .map(str::to_owned)
        .or_else(|| cfg.reviewer.clone())
}

// frob:ticket 01MAMTBRC743WJYJW76RB1K4R0
/// Judge the packet through [`gob_review::review_packets`], then recheck that nothing moved meanwhile.
fn judge(
    ws: &Workspace,
    id: TicketId,
    ask: &Ask<'_>,
    (cfg, changes): (&gob_review::ReviewConfig, &Changes),
) -> Result<gob_review::Reviewed> {
    let listed = gob_review::reviewers_at_base(&ws.root);
    let asked = BTreeMap::from([("waiver".to_owned(), packet(id, ask, changes))]);
    let req = gob_review::Request {
        root: &ws.root,
        cfg,
        name: reviewer_name(ask, cfg),
        listed: &listed.names,
        base_ref: listed.base_ref.as_deref(),
        review: ask.verdict_file.is_none(),
        verdict_file: ask.verdict_file,
        reason: Some(&ask.claim.reason),
        files: &changes.files,
        extra_stock: &["waiver", "waive", "waived"],
        keep_rejected: false,
    };
    let done = gob_review::review_packets(&req, &asked).map_err(refused)?;
    let again = of_ticket(ws, id)?;
    let now = BTreeMap::from([(
        "waiver".to_owned(),
        packet(id, ask, &again).subject_digest(),
    )]);
    gob_review::recheck(&asked, &now).map_err(refused)?;
    Ok(done)
}

// frob:ticket 01MAMTBRC743WJYJW76RB1K4R0
/// Have a reviewer agent judge the waiver of ticket `id` and record the verdict; nothing is written unless it approves.
///
/// # Errors
///
/// `E-EVIDENCE-WAIVER-REASON` (W1), the `E-REVIEW-*` refusals of the shared review path (no runner, not
/// listed, the reviewer authored the change, rejected, void verdict, stale), or ledger and git failures.
pub fn review_waiver(ws: &Workspace, id: TicketId, ask: &Ask<'_>) -> Result<Recorded> {
    if let Err((message, remedy)) = check_reason(&ask.claim.reason) {
        return Err(reason_error(message, remedy));
    }
    // frob:ticket 01MBAGQFYMXX6WD8404GM1R757
    // Refuse an unconfigured runner before the ticket's base history is walked: that walk is the whole cost of this verb.
    let cfg = gob_review::review_at_base(&ws.root);
    gob_review::require_runner(
        ask.verdict_file.is_none(),
        reviewer_name(ask, &cfg).as_deref(),
        &cfg,
    )
    .map_err(refused)?;
    let changes = of_ticket(ws, id)?;
    let done = judge(ws, id, ask, (&cfg, &changes))?;
    let docs: Vec<String> = done.docs.into_values().collect();
    let appended = crate::events::append_review(
        &ws.ledger,
        id,
        &crate::events::Review {
            scope: ask.claim.review_scope(),
            kind: (!ask.claim.kind.is_empty()).then(|| ask.claim.kind.clone()),
            reason: ask.claim.reason.clone(),
            reviewer: done.principal.clone(),
            subject: ask.claim.subject(id),
            verdict: crate::attestation::escape_non_ascii(&docs.join("\n")),
        },
    )?;
    tracing::info!(reviewer = %done.principal, scope = %ask.claim.scope, "waiver review approved");
    Ok(Recorded {
        event: appended.event.to_string(),
        commit: appended.commit.to_string(),
        reviewer: done.principal,
    })
}

/// The registry entries of the waiver refusals: `frob explain CODE` prints them.
mod docs {
    macro_rules! doc {
        ($name:ident, $code:literal, $summary:literal, $next:literal) => {
            // frob:ticket 01MAMTBRC743WJYJW76RB1K4R0
            pub(super) const $name: gob_cli::ErrorDoc = gob_cli::ErrorDoc {
                code: $code,
                product: Some("frob"),
                summary: $summary,
                next: $next,
                topic: "tickets",
            };
        };
    }

    doc!(
        UNREVIEWED,
        "E-DONE-WAIVER-UNREVIEWED",
        "A ticket whose type is in `[pm.evidence] waiver_review` (default bug, incident, security) used `--no-regression` or `--no-evidence` and no listed reviewer agent judged that exact scope, kind and reason. A reviewer that did not write the change runs `frob ticket evidence waive`; a waiver is never self-approved, and a verdict whose reviewer is no longer listed at the base ref does not stand.",
        "ticket evidence waive <ticket> --scope regression --kind <kind> --reason <why> --review"
    );
    doc!(
        REASON,
        "E-EVIDENCE-WAIVER-REASON",
        "The reason of a waiver on a reviewed type is too thin: it needs at least 20 characters and three words that are not stock phrases. Say what is not testable and what was done instead (a manual repro, a CI run URL, a monitor).",
        "ticket evidence waive <ticket> --scope regression --kind <kind> --reason <why> --review"
    );

    gob_cli::error_docs!(UNREVIEWED, REASON);
}
