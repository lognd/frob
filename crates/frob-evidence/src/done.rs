//! The definition of done as close guards: every entry of `[pm] done_requires` is enforced (pm-and-releases.md section 4).
// frob:ticket 01M40WS6200M99J09D5XGAS05X

use std::path::Path;

use frob_ledger::event::{ChangelogExemptData, EventBody, LandExemptData};
use frob_ledger::guards::{CloseContext, CloseGuard, GuardFailure};
use frob_ledger::model::{Category, LinkKind, Outcome, Ticket, TicketType};
use frob_ledger::{EventId, Ledger, TicketId};
use frob_pm::{DoneRequirement, PmConfig};

use crate::class_low::ClassFloors;
use crate::error::{EvidenceError, Result as EvResult};

/// Stable code of a criterion that has no passing evidence or attestation bound to it.
pub const CODE_CRITERIA: &str = "E-DONE-CRITERIA-UNBOUND";
/// Stable code of a story, bug or security ticket closed with no acceptance criteria at all (~H1NWDN9).
pub const CODE_NO_CRITERIA: &str = "E-DONE-NO-CRITERIA";
/// Stable code of a ticket that still has open children.
pub const CODE_CHILDREN: &str = "E-DONE-OPEN-CHILDREN";
/// Stable code of a ticket that is still blocked by an open ticket (`no_open_blockers`, ~G7AXHR1).
pub const CODE_BLOCKERS: &str = "E-DONE-OPEN-BLOCKERS";
/// Stable code of a requirement that cannot be evaluated yet (Unresolved, never a silent pass).
pub const CODE_UNRESOLVED: &str = "E-DONE-UNRESOLVED";
/// Stable code of a bug or incident closed without a named regression test.
pub const CODE_REGRESSION: &str = crate::commit::regression::CODE_REGRESSION_MISSING;
/// Stable code of a missing changelog fragment (REL003).
pub const CODE_FRAGMENT: &str = "E-DONE-CHANGELOG-FRAGMENT";

/// Stable code of a done close whose ticket branch holds commits the base lacks (~CKZS2R3).
pub const CODE_UNMERGED: &str = "E-DONE-UNMERGED";

/// Most unmerged commits a refusal or doctor issue lists by name.
const UNMERGED_LIST_CAP: usize = 5;

/// Flavour of a ticket that carries a measured target (pm-and-releases.md section 3).
const OBJECTIVE_FLAVOUR: &str = "quality_objective";

// frob:ticket 01M41KT4RMYMMP9SSFN8RZK7QV
/// Whether the done guards (evidence, criteria, children, fragment) apply to a close with `outcome`.
///
/// Only `done` and `fixed` claim a change was made; `invalid`, `duplicate` and `wont-fix` close on a reason alone. A missing outcome is judged strictly (the outcome guard refuses it anyway). `ticket close`, `land` and both guards read this one answer.
pub fn guards_apply(outcome: Option<Outcome>) -> bool {
    let applies = !matches!(
        outcome,
        Some(Outcome::Invalid | Outcome::Duplicate | Outcome::WontFix)
    );
    tracing::debug!(?outcome, applies, "done guards applicability");
    applies
}

/// The usage message when a close with `outcome` needs a `--reason` and `reason` is missing or blank; `None` when nothing is wrong.
///
/// Shared by `ticket close` and `land` so both demand the same thing of `invalid`, `duplicate` and `wont-fix`.
// frob:ticket 01M41KT4RMYMMP9SSFN8RZK7QV
pub fn missing_reason(outcome: Option<Outcome>, reason: Option<&str>) -> Option<String> {
    if guards_apply(outcome) || reason.is_some_and(|r| !r.trim().is_empty()) {
        return None;
    }
    Some(format!(
        "closing as {} needs --reason <text> saying why (no evidence or changelog is asked for)",
        outcome.map_or("this outcome", Outcome::as_str)
    ))
}

// frob:ticket 01M1T07NXZ5WQR200M5H1NWDN9
/// Ledger label that explicitly waives the zero-criteria refusal for one ticket (~SEWGFDJ).
pub const NO_CRITERIA_LABEL: &str = "no-criteria";

// frob:ticket 01M7AV6DMGJBMR5ATRTSEWGFDJ
/// Whether tickets of `ty` must state at least one acceptance criterion to close as completed work.
///
/// Every type that claims a change (story, task, bug, security, invariant, incident) needs one; chore, docs and epic (whose criteria are its children) and repo-declared custom types have nothing to state, and a forced criterion there would be ceremonial text that looks like verification.
pub fn criteria_required(ty: TicketType) -> bool {
    !matches!(
        ty,
        TicketType::Chore | TicketType::Docs | TicketType::Epic | TicketType::Custom
    )
}

// frob:ticket 01M7AV6DMGJBMR5ATRTSEWGFDJ
/// Whether `labels` carry the explicit [`NO_CRITERIA_LABEL`] waiver, which the ledger records as a label event.
pub fn criteria_waived(labels: &[String]) -> bool {
    let waived = labels.iter().any(|l| l == NO_CRITERIA_LABEL);
    tracing::debug!(waived, "zero-criteria waiver label");
    waived
}

// frob:ticket 01M9NENX43ECY70CDR03RAQ271
/// Whether a criterion states a behaviour in Given/When/Then form: all three words appear, in that order.
pub fn is_gwt(text: &str) -> bool {
    let lower = text.to_lowercase();
    let mut words = lower.split(|c: char| !c.is_alphanumeric());
    ["given", "when", "then"]
        .iter()
        .all(|want| words.any(|w| w == *want))
}

// frob:ticket 01MAMTBJY0NAWRXJKN6Y06DS7C
/// `[pm.evidence] landed_max_points` from the base ref's `frob.toml` (a branch cannot lower its own floor), else the working copy's.
pub(crate) fn landed_max_points(root: &Path, base: &str, local: &PmConfig) -> u32 {
    match PmConfig::load_repo_wide(root, base) {
        Ok(wide) => wide.evidence.landed_max_points,
        Err(e) => {
            tracing::debug!(error = %e, "base-ref [pm.evidence] unreadable; using the working copy");
            local.evidence.landed_max_points
        }
    }
}

// frob:ticket 01MAMTBM969N4SD4CW62M8SCPG
/// `[pm.evidence] max_tests_per_criterion` from the base ref's `frob.toml`, else the working copy's.
pub(crate) fn max_tests_per_criterion(root: &Path, base: &str, local: &PmConfig) -> usize {
    let n = match PmConfig::load_repo_wide(root, base) {
        Ok(wide) => wide.evidence.max_tests_per_criterion,
        Err(e) => {
            tracing::debug!(error = %e, "base-ref [pm.evidence] unreadable; using the working copy");
            local.evidence.max_tests_per_criterion
        }
    };
    n as usize
}

// frob:ticket 01MAMTBQ1PC6MBZYSX7N3R3DHS
/// `[pm.evidence] regression_types` and `regression` from the base ref's `frob.toml`, else the working copy's.
pub(crate) fn regression_policy(
    root: &Path,
    base: &str,
    local: &PmConfig,
) -> (Vec<TicketType>, crate::commit::regression::Ask, bool) {
    let table = match PmConfig::load_repo_wide(root, base) {
        Ok(wide) => wide.evidence,
        Err(e) => {
            tracing::debug!(error = %e, "base-ref [pm.evidence] unreadable; using the working copy");
            local.evidence.clone()
        }
    };
    (
        table.regression_types,
        crate::commit::regression::Ask::parse(&table.regression),
        table.regression_fallback.trim() != "none",
    )
}

// frob:ticket 01MAMTBNNEKD7BRJSB81G4J6DE
/// `[pm.evidence] summary_sources` from the base ref's `frob.toml`, else the working copy's.
pub(crate) fn summary_sources(root: &Path, base: &str, local: &PmConfig) -> Vec<String> {
    match PmConfig::load_repo_wide(root, base) {
        Ok(wide) => wide.evidence.summary_sources,
        Err(e) => {
            tracing::debug!(error = %e, "base-ref [pm.evidence] unreadable; using the working copy");
            local.evidence.summary_sources.clone()
        }
    }
}

// frob:ticket 01MAMTBM969N4SD4CW62M8SCPG
/// The close-time tie verdict (M2 to M4): the first criterion-bound `measured` record that is unrelated to the change or stale.
///
/// A store or git failure reading the evidence is logged and judged as no failure: the floors still apply.
fn tie_failure(
    ledger: &Ledger,
    id: TicketId,
    root: &Path,
    handle: &str,
    max: usize,
) -> Option<GuardFailure> {
    let cfg = gob_config::load::<crate::config::EvidenceTable>(root, "frob")
        .ok()?
        .value;
    let store = crate::store::BlobStore::open(&cfg, ledger.repo()).ok()?;
    match crate::commit::tie::close_failure(
        ledger,
        &store,
        id,
        handle,
        max,
        &crate::commit::tie::NoGraph,
    ) {
        Ok(f) => f,
        Err(e) => {
            tracing::warn!(error = %e, "tie checks could not run at close");
            None
        }
    }
}

// frob:ticket 01MAMTBHDXRDBZDGGVS182S5BY
/// The verdict of L3 to L5 re-run on the ticket's `commit` records; a check that cannot run is logged and does not refuse.
fn commit_recheck(ledger: &Ledger, id: TicketId) -> Option<GuardFailure> {
    match crate::commit::close_failure(ledger, id) {
        Ok(f) => f,
        Err(e) => {
            tracing::warn!(error = %e, "commit re-check could not run at close");
            None
        }
    }
}

/// What the ticket's changelog fragment looks like on disk, judged by the compile's own validator.
#[derive(Debug, Clone, PartialEq, Eq)]
enum FragmentState {
    /// No `changelog.d/<ULID>.*.md` file.
    Missing,
    /// Every fragment of the ticket validates.
    Valid,
    /// At least one fragment fails validation; the messages name the file and the problem.
    Invalid(Vec<String>),
}

/// Enforces `[pm] done_requires` when a ticket would be closed as completed work.
#[derive(Debug, Clone)]
pub struct DoneGuard {
    tie: Option<GuardFailure>,
    // frob:ticket 01MAMTBHDXRDBZDGGVS182S5BY
    /// L3 to L5 re-run on the `commit` records that decide a criterion, when one no longer holds.
    commit_recheck: Option<GuardFailure>,
    /// The bug rule's verdict (`E-DONE-REGRESSION-MISSING`), when the ticket's type is asked a regression test.
    regression: Option<GuardFailure>,
    /// `--no-regression KIND --reason TEXT` of this close.
    no_regression: Option<(String, String)>,
    requires: Vec<DoneRequirement>,
    open_children: Vec<String>,
    /// Blockers (`handle (title)`) whose category is not `done`.
    open_blockers: Vec<String>,
    fragment: FragmentState,
    /// The evidence class floors (`E-DONE-CLASS-LOW`, ~DS7C).
    floors: ClassFloors,
    /// Ticket types `[pm] changelog_exempt_types` does not ask for a fragment.
    exempt_types: Vec<TicketType>,
    /// The ticket's type is in `[pm] changelog_tests_only_types` and its branch diff touches only tests (~11PE6E1).
    tests_only: bool,
    bypass: Option<String>,
    // frob:ticket 01MAMTBRC743WJYJW76RB1K4R0
    /// W1 and W2: whether this ticket's waivers need a reviewer's verdict, and which verdicts stand.
    waiver: crate::waiver::Policy,
    /// A `changelog-exempt` event already on the ticket.
    recorded_exemption: bool,
    /// The reason of this close's `--no-changelog --reason`.
    no_changelog: Option<String>,
}

impl DoneGuard {
    /// A guard for ticket `id` with the requirements of `<root>/frob.toml`, its open children read from `ledger` and its fragment looked up under `<root>/changelog.d`.
    ///
    /// # Errors
    ///
    /// [`EvidenceError::Config`] for an unreadable `[pm]` table, ledger failures reading the children.
    pub fn for_ticket(ledger: &Ledger, id: TicketId, root: &Path) -> EvResult<Self> {
        let pm = PmConfig::load(root).map_err(|e| EvidenceError::Config(e.to_string()))?;
        let landed_max = landed_max_points(root, &ledger.config().ref_name, &pm);
        let view = ledger.show(id)?;
        let open_children = view
            .children
            .iter()
            .filter(|c| c.category != Category::Done)
            .map(|c| format!("{} ({})", c.handle, c.title))
            .collect();
        // frob:ticket 01M42MGNSY7N4NANEFNG7AXHR1
        let open_blockers: Vec<String> = view
            .outgoing
            .iter()
            .chain(&view.incoming)
            .filter(|l| l.kind == LinkKind::BlockedBy && l.category != Some(Category::Done))
            .map(|l| {
                format!(
                    "{} ({})",
                    l.handle.as_deref().unwrap_or("dangling"),
                    l.title.as_deref().unwrap_or("?")
                )
            })
            .collect();
        let fragment = fragment_state(root, id, &view.summary.handle);
        let recorded_exemption =
            frob_ledger::event::changelog_exemption(&ledger.events(id)?).is_some();
        let ty = view.summary.ty;
        let tests_only =
            matches!(fragment, FragmentState::Missing) && pm.pm.changelog_tests_only(ty) && {
                let base = ledger.config().ref_name.clone();
                let base = base.strip_prefix("refs/heads/").unwrap_or(&base);
                branch_is_tests_only(ledger.repo(), base, &view.summary.handle)
            };
        tracing::debug!(requires = ?pm.pm.done_requires, exempt = ?pm.pm.changelog_exempt_types, ?fragment, recorded_exemption, "done guard loaded");
        let tie = if pm
            .pm
            .done_requires
            .contains(&DoneRequirement::CriteriaEvidenced)
        {
            let max = max_tests_per_criterion(root, &ledger.config().ref_name, &pm);
            tie_failure(ledger, id, root, &view.summary.handle, max)
        } else {
            None
        };
        // frob:ticket 01MAMTBQ1PC6MBZYSX7N3R3DHS
        let (regression_types, ask, fallback) =
            regression_policy(root, &ledger.config().ref_name, &pm);
        let regression =
            if ask != crate::commit::regression::Ask::Off && regression_types.contains(&ty) {
                let store = gob_config::load::<crate::config::EvidenceTable>(root, "frob")
                    .ok()
                    .and_then(|c| crate::store::BlobStore::open(&c.value, ledger.repo()).ok());
                crate::commit::regression::close_failure_with(
                    ledger,
                    store.as_ref(),
                    id,
                    &view.summary.handle,
                    ty.as_str(),
                    ask,
                    fallback,
                )
            } else {
                None
            };
        // frob:ticket 01MAMTBRC743WJYJW76RB1K4R0
        let waiver =
            crate::waiver::Policy::load(ledger, id, root, (ty, &view.summary.handle), &pm)?;
        // frob:ticket 01MAMTBHDXRDBZDGGVS182S5BY
        let commit_recheck = commit_recheck(ledger, id);
        Ok(Self {
            tie,
            commit_recheck,
            regression,
            waiver,
            no_regression: None,
            requires: pm.pm.done_requires,
            open_children,
            open_blockers,
            fragment,
            floors: ClassFloors::read(ledger, id, landed_max)?,
            exempt_types: pm.pm.changelog_exempt_types,
            tests_only,
            bypass: None,
            recorded_exemption,
            no_changelog: None,
        })
    }

    // frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
    /// Admit the criteria `promised` (1-based, numbered now) as waiting on the train's run: their tie and class are judged when it resolves them.
    #[must_use]
    pub fn admit_deferred(mut self, promised: &[usize]) -> Self {
        self.tie = None;
        self.floors.skip(promised);
        self
    }

    /// Satisfy `changelog_fragment` without a fragment (`--no-changelog --reason <why>`); [`Self::record_exemption`] audits it.
    #[must_use]
    pub fn allow_no_changelog(mut self, reason: impl Into<String>) -> Self {
        let reason = reason.into();
        tracing::warn!(%reason, "changelog exemption requested");
        self.no_changelog = Some(reason);
        self
    }

    /// The reason of the exemption this guard was given, when there is one.
    pub fn exemption_reason(&self) -> Option<&str> {
        self.no_changelog.as_deref()
    }

    /// Write the exemption as a `changelog-exempt` event on `id`; `None` when none was requested or the ticket already carries one with this reason.
    ///
    /// Call it before the close so a crash cannot leave a closed ticket without its record; an event on a ticket whose close is then refused is harmless, and a retry with the same reason reuses it.
    ///
    /// # Errors
    ///
    /// Ledger, git or format failures.
    pub fn record_exemption(&self, ledger: &Ledger, id: TicketId) -> EvResult<Option<EventId>> {
        let Some(reason) = self.no_changelog.as_deref() else {
            return Ok(None);
        };
        let existing = frob_ledger::event::changelog_exemption(&ledger.events(id)?);
        if existing.is_some_and(|x| x.reason == reason) {
            tracing::debug!(ticket = %id, "changelog exemption already recorded; not repeated");
            return Ok(None);
        }
        let body = EventBody::ChangelogExempt(ChangelogExemptData {
            reason: reason.to_owned(),
        });
        let applied = ledger.append(id, body)?;
        let event = applied.events.first().copied().ok_or_else(|| {
            EvidenceError::Malformed("the changelog-exempt event was not written".to_owned())
        })?;
        tracing::info!(ticket = %id, event = %event, "changelog exemption audited");
        Ok(Some(event))
    }

    // frob:ticket 01MAMTBQ1PC6MBZYSX7N3R3DHS
    /// Waive the bug rule (`--no-regression KIND --reason TEXT`); [`Self::record_regression_waiver`] audits it.
    #[must_use]
    pub fn allow_no_regression(
        mut self,
        kind: impl Into<String>,
        reason: impl Into<String>,
    ) -> Self {
        let (kind, reason) = (kind.into(), reason.into());
        tracing::warn!(%kind, %reason, "regression waiver requested");
        self.no_regression = Some((kind, reason));
        self
    }

    // frob:ticket 01MAMTBQ1PC6MBZYSX7N3R3DHS
    /// Write the waiver as a scoped `evidence-bypass` event on `id` when the bug rule would have refused and `--no-regression` excused it; call it after the close succeeded.
    ///
    /// # Errors
    ///
    /// Ledger, git or format failures.
    pub fn record_regression_waiver(
        &self,
        ledger: &Ledger,
        id: TicketId,
    ) -> EvResult<Option<EventId>> {
        let (Some((kind, reason)), Some(_)) = (&self.no_regression, &self.regression) else {
            return Ok(None);
        };
        crate::events::append_scoped_bypass(ledger, id, reason, Some("regression"), Some(kind))
            .map(|a| Some(a.event))
    }

    /// Let `criteria_evidenced` through (`--no-evidence --reason <why>`); no other requirement has a bypass.
    #[must_use]
    pub fn allow_bypass(mut self, reason: impl Into<String>) -> Self {
        self.bypass = Some(reason.into());
        self
    }

    /// Notices a successful close carries: a ticket without criteria passed `criteria_evidenced` vacuously.
    pub fn warnings(&self, ticket: &Ticket) -> Vec<String> {
        let mut out = Vec::new();
        if self.requires.contains(&DoneRequirement::CriteriaEvidenced)
            && matches!(ticket.front.outcome, Some(Outcome::Done | Outcome::Fixed))
            && ticket.front.acceptance.is_empty()
            && (!criteria_required(ticket.front.ty) || criteria_waived(&ticket.front.labels))
        {
            out.push(
                "criteria_evidenced passed vacuously: the ticket has no acceptance criteria"
                    .to_owned(),
            );
        }
        out
    }

    // frob:ticket 01M1T07NXZ5WQR200M5H1NWDN9
    /// Refuse a ticket of a claiming type with zero criteria unless labelled `no-criteria`: with nothing to bind, `criteria_evidenced` would pass vacuously.
    fn has_criteria(cx: &CloseContext<'_>) -> Result<(), GuardFailure> {
        let ty = cx.ticket.front.ty;
        if !criteria_required(ty) || !cx.ticket.front.acceptance.is_empty() {
            return Ok(());
        }
        if criteria_waived(&cx.ticket.front.labels) {
            tracing::info!(handle = %cx.handle, "zero criteria waived by label");
            return Ok(());
        }
        tracing::warn!(handle = %cx.handle, ty = ty.as_str(), "refusing close with no acceptance criteria");
        Err(GuardFailure {
            code: CODE_NO_CRITERIA.to_owned(),
            message: format!(
                "closing {} as completed work needs at least one acceptance criterion: a {} ticket with none cannot fail its acceptance check",
                cx.handle,
                ty.as_str()
            ),
            remedy: Some(format!(
                "frob ticket update {} --add-acceptance \"<given/when/then>\", bind it with frob ticket evidence add, then retry; \
                 chore, docs and epic tickets are exempt (change the type if this is not a {}), or waive explicitly with the `no-criteria` label",
                cx.handle,
                ty.as_str()
            )),
        })
    }

    // frob:ticket 01M9NENX43ECY70CDR03RAQ271
    fn criteria(&self, cx: &CloseContext<'_>) -> Result<(), GuardFailure> {
        if self.bypass.is_some() {
            return Ok(());
        }
        let acceptance = &cx.ticket.front.acceptance;
        let unbound: Vec<String> = acceptance
            .iter()
            .enumerate()
            .filter(|(_, a)| !a.bound)
            .map(|(i, a)| format!("{}. {}", i + 1, a.text))
            .collect();
        if unbound.is_empty() {
            if let Some(failure) = self.tie.as_ref().or(self.commit_recheck.as_ref()) {
                return Err(failure.clone());
            }
            return self.floors.check(cx);
        }
        Err(GuardFailure {
            code: CODE_CRITERIA.to_owned(),
            message: format!(
                "closing {} needs every acceptance criterion bound to passing evidence \
                 (criteria_evidenced); unbound: {}",
                cx.handle,
                unbound.join("; ")
            ),
            remedy: Some(format!(
                "frob ticket evidence add {} --provider <nextest|command|file> --ref <ref> --accepts <N> (or --accepts-all); \
                 or, audited, frob ticket close {} --outcome done --no-evidence --reason <why>",
                cx.handle, cx.handle
            )),
        })
    }

    fn children(&self, cx: &CloseContext<'_>) -> Result<(), GuardFailure> {
        if self.open_children.is_empty() {
            return Ok(());
        }
        Err(GuardFailure {
            code: CODE_CHILDREN.to_owned(),
            message: format!(
                "closing {} needs every child closed (no_open_children); open: {}",
                cx.handle,
                self.open_children.join("; ")
            ),
            remedy: Some("close or drop each open child, then retry".to_owned()),
        })
    }

    // frob:ticket 01M42MGNSY7N4NANEFNG7AXHR1
    fn blockers(&self, cx: &CloseContext<'_>) -> Result<(), GuardFailure> {
        if self.open_blockers.is_empty() {
            return Ok(());
        }
        Err(GuardFailure {
            code: CODE_BLOCKERS.to_owned(),
            message: format!(
                "closing {} needs every blocker closed (no_open_blockers); open: {}",
                cx.handle,
                self.open_blockers.join("; ")
            ),
            remedy: Some(
                "close each blocker, or remove the link with frob ticket unlink, then retry"
                    .to_owned(),
            ),
        })
    }

    fn objective(cx: &CloseContext<'_>) -> Result<(), GuardFailure> {
        if cx.ticket.front.flavour.as_deref() != Some(OBJECTIVE_FLAVOUR) {
            return Ok(());
        }
        Err(unresolved(
            cx,
            "objective_target_met",
            "a quality objective's target and its measured value are not stored on tickets yet (pm-and-releases.md section 3)",
        ))
    }

    fn docs(cx: &CloseContext<'_>) -> Result<(), GuardFailure> {
        Err(unresolved(
            cx,
            "docs_touched_or_excepted",
            "no docs exception record exists yet and the close sees no diff to judge whether docs were touched",
        ))
    }

    // frob:ticket 01M4069WD4P8ZZ5HGQ5HE2EX99
    fn fragment(&self, cx: &CloseContext<'_>) -> Result<(), GuardFailure> {
        if self.no_changelog.is_some() || self.recorded_exemption {
            return Ok(());
        }
        let ty = cx.ticket.front.ty;
        match &self.fragment {
            FragmentState::Valid => Ok(()),
            FragmentState::Missing if self.exempt_types.contains(&ty) => {
                tracing::info!(handle = %cx.handle, ty = ty.as_str(), "changelog_fragment: type is exempt, no fragment asked");
                Ok(())
            }
            // frob:ticket 01M4KS76RYYQ9Z3YFQA11PE6E1
            FragmentState::Missing if self.tests_only => {
                tracing::info!(handle = %cx.handle, ty = ty.as_str(), "changelog_fragment: diff touches only tests, no fragment asked");
                Ok(())
            }
            FragmentState::Missing => Err(GuardFailure {
                code: CODE_FRAGMENT.to_owned(),
                message: format!(
                    "closing {} needs a changelog fragment (changelog_fragment, REL003, ~HE2EX99): \
                     changelog.d/{}.<type>.md must exist",
                    cx.handle, cx.ticket.front.id
                ),
                // frob:ticket 01M4069WHH6KXYWDAJD3TXB8SR
                remedy: Some(format!(
                    "run `frob ticket fragment {h}` in the ticket's worktree (writes changelog.d/<ULID>.<type>.md from the title; \
                     add --type added|changed|fixed|removed|deprecated|security and --sentence \"<one user-facing sentence>\" to set them), \
                     edit the sentence, and commit it; \
                     or, when the change has no user-visible effect, close with `--no-changelog --reason <why>` (audited as a changelog-exempt event)",
                    h = cx.handle
                )),
            }),
            FragmentState::Invalid(problems) => Err(GuardFailure {
                code: CODE_FRAGMENT.to_owned(),
                message: format!(
                    "closing {} has an invalid changelog fragment (changelog_fragment, REL003): {}",
                    cx.handle,
                    problems.join("; ")
                ),
                remedy: Some(format!(
                    "fix what the message names, or replace the fragment with `frob ticket fragment {h} --force`, then commit it",
                    h = cx.handle
                )),
            }),
        }
    }
}

/// The refusal for a requirement that cannot be evaluated: Unresolved, never a pass.
fn unresolved(cx: &CloseContext<'_>, name: &str, why: &str) -> GuardFailure {
    GuardFailure {
        code: CODE_UNRESOLVED.to_owned(),
        message: format!(
            "Unresolved: {name} cannot be evaluated for {} yet: {why}",
            cx.handle
        ),
        remedy: Some(format!(
            "remove {name} from [pm] done_requires in frob.toml until it can be evaluated"
        )),
    }
}

/// Validate the fragments of ticket `id` (handle `handle`) under `<root>/changelog.d` with `frob-release`'s validator.
fn fragment_state(root: &Path, id: TicketId, handle: &str) -> FragmentState {
    let ulid = id.to_string();
    let resolver = |u: &str| u.eq_ignore_ascii_case(&ulid).then(|| handle.to_owned());
    match frob_release::fragment::validate_ticket(&root.join("changelog.d"), &ulid, &resolver) {
        Ok(found) if found.is_empty() => FragmentState::Missing,
        Ok(_) => FragmentState::Valid,
        Err(errs) => FragmentState::Invalid(errs.iter().map(ToString::to_string).collect()),
    }
}

impl CloseGuard for DoneGuard {
    fn name(&self) -> &'static str {
        "done_requires"
    }

    fn check(&self, cx: &CloseContext<'_>) -> Result<(), GuardFailure> {
        if !guards_apply(cx.outcome) {
            return Ok(());
        }
        // Always on: not a `done_requires` entry, since the requirement enum lives outside this ticket's scope.
        if let Err(f) = self.blockers(cx) {
            tracing::info!(code = %f.code, "no_open_blockers refused");
            return Err(f);
        }
        // Always on, before the configured requirements: zero criteria is a different defect from unbound ones and has no bypass.
        if let Err(f) = Self::has_criteria(cx) {
            tracing::info!(code = %f.code, ty = cx.ticket.front.ty.as_str(), "zero acceptance criteria refused");
            return Err(f);
        }
        for req in &self.requires {
            let verdict = match req {
                DoneRequirement::CriteriaEvidenced => self.criteria(cx),
                DoneRequirement::NoOpenChildren => self.children(cx),
                DoneRequirement::ObjectiveTargetMet => Self::objective(cx),
                DoneRequirement::DocsTouchedOrExcepted => Self::docs(cx),
                DoneRequirement::ChangelogFragment => self.fragment(cx),
            };
            if let Err(f) = &verdict {
                tracing::info!(requirement = ?req, code = %f.code, "done requirement refused");
            }
            verdict?;
        }
        // frob:ticket 01MAMTBQ1PC6MBZYSX7N3R3DHS
        // Not excused by `--no-evidence`: only `--no-regression` waives the bug rule.
        if let (Some(f), None) = (&self.regression, &self.no_regression) {
            tracing::info!(code = %f.code, "regression rule refused");
            return Err(f.clone());
        }
        self.waivers_reviewed()
    }
}

impl DoneGuard {
    // frob:ticket 01MAMTBRC743WJYJW76RB1K4R0
    /// W1 and W2: every waiver this close uses on a type in `waiver_review` has a substantive reason and a standing reviewer verdict.
    fn waivers_reviewed(&self) -> Result<(), GuardFailure> {
        use crate::waiver::{Claim, SCOPE_EVIDENCE, SCOPE_REGRESSION};
        if let (Some((kind, reason)), Some(_)) = (&self.no_regression, &self.regression) {
            let claim = Claim::new(SCOPE_REGRESSION, Some(kind), reason);
            self.waiver.check_used(&claim)?;
        }
        if let Some(reason) = &self.bypass {
            self.waiver
                .check_used(&Claim::new(SCOPE_EVIDENCE, None, reason))?;
        }
        Ok(())
    }
}

// frob:ticket 01M9AEK1Q5QH1G8S6WTSS778GB
// frob:ticket 01M4KS76RYYQ9Z3YFQA11PE6E1
/// Whether every path in `paths` is a test file (see [`gob_symbols::is_test_path`]); an empty list is not tests-only, so a no-op diff never earns the exemption.
pub fn paths_are_tests_only(paths: &[&str]) -> bool {
    !paths.is_empty() && paths.iter().all(|p| gob_symbols::is_test_path(p))
}

// frob:ticket 01M4KS76RYYQ9Z3YFQA11PE6E1
/// Whether the branch of ticket `handle` differs from `base` (since their merge base) in test files only.
///
/// Conservative: a missing branch, an unresolvable base, no merge base, a git failure, an empty diff or any non-test path answers `false`.
pub fn branch_is_tests_only(repo: &gob_git::Repo, base: &str, handle: &str) -> bool {
    let branch = format!("refs/heads/{}", ticket_branch(handle));
    if repo.rev_parse(&branch).is_err() {
        tracing::debug!(%branch, "tests-only: ticket branch is absent");
        return false;
    }
    let mb = match repo.merge_base(base, &branch) {
        Ok(Some(oid)) => oid,
        Ok(None) => {
            tracing::debug!(%branch, base, "tests-only: no merge base");
            return false;
        }
        Err(err) => {
            tracing::warn!(%err, base, "tests-only: base does not resolve");
            return false;
        }
    };
    let changed = match repo.diff_names(
        &gob_git::TreeRef::Oid(mb),
        &gob_git::TreeRef::Ref(branch.clone()),
    ) {
        Ok(c) => c,
        Err(err) => {
            tracing::warn!(%err, %branch, "tests-only: diff failed");
            return false;
        }
    };
    let paths: Vec<&str> = changed.iter().map(|c| c.path.as_str()).collect();
    let only = paths_are_tests_only(&paths);
    tracing::debug!(%branch, files = paths.len(), only, "tests-only classification");
    only
}

// frob:ticket 01M42M1KBKRWKN4D3A1CKZS2R3
/// The branch `frob work` creates for ticket `handle` (`~` optional).
pub fn ticket_branch(handle: &str) -> String {
    format!("ticket/{}", handle.trim_start_matches('~'))
}

// frob:ticket 01M42M1KBKRWKN4D3A1CKZS2R3
/// Commits of the ticket branch of `handle` that `base` lacks, as `oid subject` lines, plus whether the list was cut.
///
/// A ticket branch that no longer exists (deleted after landing) has none, so such a ticket closes cleanly.
///
/// # Errors
///
/// [`EvidenceError::Git`] when `base` does not resolve or history cannot be read.
pub fn unmerged_commits(
    repo: &gob_git::Repo,
    base: &str,
    handle: &str,
) -> EvResult<(Vec<String>, bool)> {
    let branch = format!("refs/heads/{}", ticket_branch(handle));
    if repo.rev_parse(&branch).is_err() {
        tracing::debug!(%branch, "ticket branch is absent; nothing unmerged");
        return Ok((Vec::new(), false));
    }
    let found = repo.commits_not_in(&branch, base, UNMERGED_LIST_CAP + 1)?;
    let more = found.len() > UNMERGED_LIST_CAP;
    let lines = found
        .into_iter()
        .take(UNMERGED_LIST_CAP)
        .map(|(oid, subject)| format!("{} {subject}", &oid.to_string()[..12]))
        .collect();
    Ok((lines, more))
}

// frob:ticket 01M42M1KBKRWKN4D3A1CKZS2R3
/// Refuses `done` and `fixed` while the ticket branch holds commits not reachable from the base.
///
/// `land` merges before it closes and does not build this guard; `--no-land --reason` is the audited escape hatch.
#[derive(Debug, Clone, Default)]
pub struct MergedGuard {
    unmerged: Vec<String>,
    more: bool,
    base: String,
    no_land: Option<String>,
    recorded_exemption: bool,
}

impl MergedGuard {
    /// A guard for ticket `id` (handle `handle`) judged against branch `base` of `repo`.
    ///
    /// # Errors
    ///
    /// [`EvidenceError::Git`] reading history, ledger failures reading the events.
    pub fn for_ticket(
        ledger: &Ledger,
        repo: &gob_git::Repo,
        id: TicketId,
        base: &str,
        handle: &str,
    ) -> EvResult<Self> {
        let (unmerged, more) = unmerged_commits(repo, base, handle)?;
        let recorded_exemption = frob_ledger::event::land_exemption(&ledger.events(id)?).is_some();
        tracing::debug!(
            count = unmerged.len(),
            more,
            recorded_exemption,
            "merged guard loaded"
        );
        Ok(Self {
            unmerged,
            more,
            base: base.to_owned(),
            no_land: None,
            recorded_exemption,
        })
    }

    /// Let the close through with unmerged commits (`--no-land --reason <why>`); [`Self::record_exemption`] audits it.
    #[must_use]
    pub fn allow_no_land(mut self, reason: impl Into<String>) -> Self {
        let reason = reason.into();
        tracing::warn!(%reason, "unmerged-branch exemption requested");
        self.no_land = Some(reason);
        self
    }

    /// Write the exemption as a `land-exempt` event on `id`; `None` when none was requested or one with this reason exists.
    ///
    /// Call it before the close so a crash cannot leave a closed ticket without its record.
    ///
    /// # Errors
    ///
    /// Ledger, git or format failures.
    pub fn record_exemption(&self, ledger: &Ledger, id: TicketId) -> EvResult<Option<EventId>> {
        let Some(reason) = self.no_land.as_deref() else {
            return Ok(None);
        };
        if self.unmerged.is_empty() {
            return Ok(None);
        }
        let existing = frob_ledger::event::land_exemption(&ledger.events(id)?);
        if existing.is_some_and(|x| x.reason == reason) {
            return Ok(None);
        }
        let applied = ledger.append(
            id,
            EventBody::LandExempt(LandExemptData {
                reason: reason.to_owned(),
            }),
        )?;
        let event = applied.events.first().copied().ok_or_else(|| {
            EvidenceError::Malformed("the land-exempt event was not written".to_owned())
        })?;
        tracing::info!(ticket = %id, event = %event, "unmerged-branch exemption audited");
        Ok(Some(event))
    }
}

impl CloseGuard for MergedGuard {
    fn name(&self) -> &'static str {
        "branch_merged"
    }

    fn check(&self, cx: &CloseContext<'_>) -> Result<(), GuardFailure> {
        if !guards_apply(cx.outcome)
            || self.unmerged.is_empty()
            || self.no_land.is_some()
            || self.recorded_exemption
        {
            return Ok(());
        }
        let more = if self.more { "; and more" } else { "" };
        Err(GuardFailure {
            code: CODE_UNMERGED.to_owned(),
            message: format!(
                "closing {} as done needs its branch merged into {} (branch_merged, ~CKZS2R3); unmerged: {}{more}",
                cx.handle,
                self.base,
                self.unmerged.join("; ")
            ),
            remedy: Some(format!(
                "frob land {h}; or, when the work lives elsewhere, audited, frob ticket close {h} --outcome done --no-land --reason <why>",
                h = cx.handle
            )),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use frob_ledger::LedgerConfig;
    use frob_ledger::model::TicketType;
    use frob_ledger::ops::NewTicket;
    use gob_exec::{Limits, Outcome as ExecOutcome, Runner};

    fn git(dir: &Path, args: &[&str]) {
        let spec = gob_git::git_spec(dir, args, std::time::Duration::from_secs(30));
        let out = Runner::new(Limits { jobs: 1 }).run(&spec).expect("git");
        assert_eq!(
            out.status,
            ExecOutcome::Exited(0),
            "git {args:?}: {}",
            out.stderr
        );
    }

    // frob:ticket 01M42MGNSY7N4NANEFNG7AXHR1
    // frob:tests crates/frob-evidence/src/done.rs::DoneGuard.check
    #[test]
    fn an_open_blocker_refuses_a_done_close_and_is_named_but_not_other_outcomes() {
        let dir = tempfile::tempdir().expect("tempdir");
        let p = dir.path();
        git(p, &["init", "-q"]);
        git(p, &["symbolic-ref", "HEAD", "refs/heads/main"]);
        git(p, &["config", "user.name", "T"]);
        git(p, &["config", "user.email", "t@example.com"]);
        git(p, &["commit", "-q", "--allow-empty", "-m", "base"]);
        let ledger = Ledger::open(
            gob_git::Repo::discover(p).expect("repo"),
            LedgerConfig::default(),
            std::sync::Arc::new(gob_time::SystemClock),
        );
        let upstream = ledger
            .new_ticket(NewTicket::new("Blocker", TicketType::Chore))
            .expect("blocker");
        let mut req = NewTicket::new("Blocked", TicketType::Chore);
        req.blocked_by = vec![upstream.ticket.front.id];
        let downstream = ledger.new_ticket(req).expect("blocked");
        let id = downstream.ticket.front.id;

        let guard = DoneGuard::for_ticket(&ledger, id, p).expect("guard");
        let cx = |outcome| CloseContext {
            ticket: &downstream.ticket,
            handle: &downstream.handle,
            outcome,
        };
        let f = guard.check(&cx(Some(Outcome::Done))).expect_err("refused");
        assert_eq!(f.code, CODE_BLOCKERS);
        assert!(f.message.contains(&upstream.handle), "{}", f.message);
        assert!(guard.check(&cx(Some(Outcome::WontFix))).is_ok());
    }

    /// A repository at `p` with `frob.toml` = `toml`, a ledger over it and one ticket of `ty`.
    fn repo_with(p: &Path, toml: &str, ty: TicketType) -> (Ledger, frob_ledger::ledger::Applied) {
        git(p, &["init", "-q"]);
        git(p, &["symbolic-ref", "HEAD", "refs/heads/main"]);
        git(p, &["config", "user.name", "T"]);
        git(p, &["config", "user.email", "t@example.com"]);
        git(p, &["commit", "-q", "--allow-empty", "-m", "base"]);
        std::fs::write(p.join("frob.toml"), toml).expect("frob.toml");
        let ledger = Ledger::open(
            gob_git::Repo::discover(p).expect("repo"),
            LedgerConfig::default(),
            std::sync::Arc::new(gob_time::SystemClock),
        );
        let made = ledger
            .new_ticket(NewTicket::new("Subject", ty))
            .expect("ticket");
        (ledger, made)
    }

    /// The verdict of the `changelog_fragment` requirement alone for a fresh ticket of `ty` under `toml`, with `fragment` written to `changelog.d/<ULID>.changed.md` first when given.
    fn fragment_verdict(
        toml: &str,
        ty: TicketType,
        fragment: Option<&str>,
    ) -> Result<(), GuardFailure> {
        let dir = tempfile::tempdir().expect("tempdir");
        let p = dir.path();
        let (ledger, made) = repo_with(p, toml, ty);
        let id = made.ticket.front.id;
        if let Some(body) = fragment {
            std::fs::create_dir_all(p.join("changelog.d")).expect("mkdir");
            std::fs::write(p.join(format!("changelog.d/{id}.changed.md")), body).expect("fragment");
        }
        let guard = DoneGuard::for_ticket(&ledger, id, p).expect("guard");
        let cx = CloseContext {
            ticket: &made.ticket,
            handle: &made.handle,
            outcome: Some(Outcome::Done),
        };
        guard.fragment(&cx)
    }

    // frob:ticket 01M6H40PZZE3V5ZA9DD3T6JNG5
    // frob:tests crates/frob-evidence/src/done.rs::missing_reason
    #[test]
    fn reason_only_outcomes_demand_a_non_blank_reason() {
        let msg = missing_reason(Some(Outcome::WontFix), None).expect("needs a reason");
        assert!(msg.contains("--reason"), "{msg}");
        assert!(missing_reason(Some(Outcome::Duplicate), Some("  ")).is_some());
        assert!(missing_reason(Some(Outcome::WontFix), Some("out of scope")).is_none());
        assert!(missing_reason(Some(Outcome::Done), None).is_none());
    }

    // frob:ticket 01M6H40PZZE3V5ZA9DD3T6JNG5
    // frob:tests crates/frob-evidence/src/done.rs::DoneGuard.allow_bypass
    // frob:tests crates/frob-evidence/src/done.rs::DoneGuard.exemption_reason
    #[test]
    fn the_bypass_and_the_exemption_are_remembered_by_the_guard() {
        let dir = tempfile::tempdir().expect("tempdir");
        let p = dir.path();
        let (ledger, _) = repo_with(
            p,
            "[pm]\ndone_requires = [\"criteria_evidenced\"]\n[pm.evidence]\nwaiver_review = []\n",
            TicketType::Bug,
        );
        let mut req = NewTicket::new("Claims a behaviour", TicketType::Bug);
        req.acceptance = vec!["given a when b then c".to_owned()];
        let made = ledger.new_ticket(req).expect("ticket");
        let cx = CloseContext {
            ticket: &made.ticket,
            handle: &made.handle,
            outcome: Some(Outcome::Done),
        };
        let guard = DoneGuard::for_ticket(&ledger, made.ticket.front.id, p).expect("guard");
        assert_eq!(guard.exemption_reason(), None);
        assert_eq!(guard.check(&cx).expect_err("unbound").code, CODE_CRITERIA);
        let guard = guard.allow_bypass("verified by hand");
        // frob:ticket 01MAMTBQ1PC6MBZYSX7N3R3DHS
        // A bug also needs a regression test, and `--no-evidence` does not excuse that.
        assert_eq!(
            guard.check(&cx).expect_err("bug rule").code,
            CODE_REGRESSION
        );
        let guard = guard.allow_no_regression("environment", "needs the vendor board");
        assert!(guard.check(&cx).is_ok());
        let guard = guard.allow_no_changelog("tests only");
        assert_eq!(guard.exemption_reason(), Some("tests only"));
    }

    // frob:ticket 01M9NENX43ECY70CDR03RAQ271
    // frob:tests crates/frob-evidence/src/done.rs::is_gwt
    #[test]
    fn a_criterion_is_given_when_then_only_with_all_three_words_in_order() {
        assert!(is_gwt("Given a ticket, when it closes, then it is done"));
        assert!(is_gwt("given a when b then c"));
        assert!(!is_gwt("the widget works"));
        assert!(!is_gwt("then it closes when given"));
        assert!(!is_gwt("a given then nothing"));
    }

    const FRAGMENT_ONLY: &str = "[pm]\ndone_requires = [\"changelog_fragment\"]\n";

    // frob:ticket 01M4CTTZGDBKBNQ0CTEYYJGRFJ
    // frob:tests crates/frob-evidence/src/done.rs::DoneGuard.check
    #[test]
    fn epic_and_docs_tickets_close_without_a_fragment_by_default() {
        for ty in [TicketType::Epic, TicketType::Docs] {
            assert!(
                fragment_verdict(FRAGMENT_ONLY, ty, None).is_ok(),
                "{ty:?} is exempt by default"
            );
        }
    }

    // frob:ticket 01M4CTTZGDBKBNQ0CTEYYJGRFJ
    // frob:tests crates/frob-evidence/src/done.rs::DoneGuard.check
    #[test]
    fn other_types_still_need_a_fragment_and_unknown_defaults_stay_strict() {
        for ty in [
            TicketType::Task,
            TicketType::Bug,
            TicketType::Chore,
            TicketType::Custom,
        ] {
            let f = fragment_verdict(FRAGMENT_ONLY, ty, None).expect_err("refused");
            assert_eq!(f.code, CODE_FRAGMENT, "{ty:?}");
        }
    }

    // frob:ticket 01M4CTTZGDBKBNQ0CTEYYJGRFJ
    // frob:tests crates/frob-evidence/src/done.rs::DoneGuard.check
    #[test]
    fn a_docs_ticket_opts_in_by_emptying_the_exempt_list_or_writing_a_fragment() {
        let strict =
            "[pm]\ndone_requires = [\"changelog_fragment\"]\nchangelog_exempt_types = []\n";
        let f = fragment_verdict(strict, TicketType::Docs, None).expect_err("opted in");
        assert_eq!(f.code, CODE_FRAGMENT);
        assert!(fragment_verdict(strict, TicketType::Docs, Some("Documented a thing.\n")).is_ok());
    }

    // frob:ticket 01M4CTTZGDBKBNQ0CTEYYJGRFJ
    // frob:tests crates/frob-evidence/src/done.rs::DoneGuard.check
    #[test]
    fn a_docs_ticket_opts_in_by_emptying_the_exempt_list_or_writing_a_fragment_part_2() {
        // An exempt type that carries a fragment still has it validated.
        let bad = fragment_verdict(FRAGMENT_ONLY, TicketType::Docs, Some("caf\u{e9}\n"));
        assert_eq!(bad.expect_err("invalid").code, CODE_FRAGMENT);
        assert!(fragment_verdict(FRAGMENT_ONLY, TicketType::Docs, Some("Fine.\n")).is_ok());
    }

    /// The `changelog_fragment` verdict for a ticket of `ty` whose branch `ticket/<handle>` commits `files` (relative paths) on top of `main`, under `toml`.
    fn tests_only_verdict(
        toml: &str,
        ty: TicketType,
        files: &[&str],
        branch: bool,
    ) -> Result<(), GuardFailure> {
        let dir = tempfile::tempdir().expect("tempdir");
        let p = dir.path();
        let (ledger, made) = repo_with(p, toml, ty);
        if branch {
            git(p, &["checkout", "-q", "-b", &ticket_branch(&made.handle)]);
            for f in files {
                let path = p.join(f);
                std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
                std::fs::write(&path, "x\n").expect("write");
                git(p, &["add", f]);
            }
            git(p, &["commit", "-q", "--allow-empty", "-m", "work"]);
            git(p, &["checkout", "-q", "main"]);
        }
        let guard = DoneGuard::for_ticket(&ledger, made.ticket.front.id, p).expect("guard");
        let cx = CloseContext {
            ticket: &made.ticket,
            handle: &made.handle,
            outcome: Some(Outcome::Done),
        };
        guard.fragment(&cx)
    }

    const TESTS_ONLY: &str = "[pm]\ndone_requires = [\"changelog_fragment\"]\nchangelog_tests_only_types = [\"chore\"]\n";

    // frob:ticket 01M4KS76RYYQ9Z3YFQA11PE6E1
    // frob:tests crates/frob-evidence/src/done.rs::DoneGuard.check
    #[test]
    fn a_listed_type_with_a_tests_only_diff_closes_without_a_fragment() {
        let ok = tests_only_verdict(
            TESTS_ONLY,
            TicketType::Chore,
            &[
                "crates/x/tests/a.rs",
                "tests/common/mod.rs",
                "pkg/test_a.py",
            ],
            true,
        );
        assert!(ok.is_ok(), "{ok:?}");
    }

    // frob:ticket 01M4KS76RYYQ9Z3YFQA11PE6E1
    // frob:tests crates/frob-evidence/src/done.rs::DoneGuard.check
    #[test]
    fn the_tests_only_exemption_stays_closed_for_mixed_empty_unlisted_absent_and_off() {
        let strict = |toml, ty, files: &[&str], branch| {
            tests_only_verdict(toml, ty, files, branch)
                .expect_err("refused")
                .code
        };
        // Mixed: one non-test file spoils it.
        let mixed = ["crates/x/tests/a.rs", "crates/x/src/lib.rs"];
        assert_eq!(
            strict(TESTS_ONLY, TicketType::Chore, &mixed, true),
            CODE_FRAGMENT
        );
        // Empty diff never qualifies.
        assert_eq!(
            strict(TESTS_ONLY, TicketType::Chore, &[], true),
            CODE_FRAGMENT
        );
        // Type not listed.
        let t = ["tests/a.rs"];
        assert_eq!(
            strict(TESTS_ONLY, TicketType::Task, &t, true),
            CODE_FRAGMENT
        );
        // No ticket branch.
        assert_eq!(
            strict(TESTS_ONLY, TicketType::Chore, &t, false),
            CODE_FRAGMENT
        );
        // Knob off (the default).
        assert_eq!(
            strict(FRAGMENT_ONLY, TicketType::Chore, &t, true),
            CODE_FRAGMENT
        );
    }

    // frob:ticket 01M4KS76RYYQ9Z3YFQA11PE6E1
    // frob:tests crates/frob-evidence/src/done.rs::paths_are_tests_only
    #[test]
    fn test_paths_are_classified_conservatively() {
        assert!(paths_are_tests_only(&[
            "tests/a.rs",
            "crates/x/tests/it/b.rs"
        ]));
        assert!(!paths_are_tests_only(&[]));
        assert!(!paths_are_tests_only(&["tests/a.rs", "README.md"]));
        assert!(!paths_are_tests_only(&["src/tests.rs"]));
    }

    // frob:ticket 01M4CTTZGDBKBNQ0CTEYYJGRFJ
    // frob:tests crates/frob-evidence/src/done.rs::DoneGuard.check
    #[test]
    fn the_exempt_list_is_configurable_to_other_types() {
        let cfg = "[pm]\ndone_requires = [\"changelog_fragment\"]\nchangelog_exempt_types = [\"chore\"]\n";
        assert!(fragment_verdict(cfg, TicketType::Chore, None).is_ok());
        assert!(fragment_verdict(cfg, TicketType::Docs, None).is_err());
    }
}
