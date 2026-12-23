//! The adoption ladder (`docs/design/shared/adoption.md` section 4, slice AD5): `[adoption] level` and `LADDER001`.
//!
//! A repository that writes `[adoption] level = N` states a fact: every predicate of levels 0 to N
//! holds today. `LADDER001` (Error) fires when one stops holding or when the level is lowered or
//! removed against the `[check] base` ref, so the ratchet only goes up. A repository without the
//! key is never judged: a heuristic never fails a build, only an opt-in does.
//!
//! Levels 0 to 4 are evaluable; a higher level is refused (an Error naming the highest) rather than
//! trusted, so the file never lies. A predicate that cannot be evaluated (a git failure, an
//! unreadable ledger config, a grimble run that fails) counts as unmet. Levels 3 and 4 run `grimble check`
//! once, in process, and read the model, evidence and vet facts from that run; level 4 also reads the
//! doc-binding rules of `frob-ack`. Level 5 stays refused until its predicates are specified.

// frob:ticket 01MA567V9PQ0KZY3ARC2VS2NWF
// frob:ticket 01MA5HPV1SY00HT06BKTEWB76D
// frob:ticket 01MADSN5E16BKQXRY16NQCBRDF
// frob:ticket 01MADW6FRVTZN0QQQ2RADX9Y5C

use std::path::Path;

use gob_check::Snapshot;
use gob_config::ConfigTable;
use gob_rules::{Finding, Rule, RuleId, Severity};
use gob_text::{FileInterner, Span, TextRange, TextSize};

use crate::product::Frob;

/// The highest level whose predicates are evaluated today (`Observe`, `Gate`, `Track`, `Model` and `Prove`).
pub const MAX_LEVEL: u8 = 4;

/// The `[adoption]` table of `frob.toml`.
#[derive(Debug, Clone, ConfigTable)]
#[config(table = "adoption")]
pub struct AdoptionTable {
    /// The highest adoption level this repository holds (0 observe, 1 gate, 2 track, 3 model, 4 prove); absent means no ratchet.
    pub level: Option<u8>,
    // frob:ticket 01MAH1FX7SERRSB9Z7QG4HZ8V8
    /// Requirements this repository chose to waive; each takes effect only with a reason, a ticket and an independent approval (`frob approve adopt:skip:CAP`).
    pub skip: Vec<AdoptionSkip>,
    /// `false` silences the `frob check` adoption footer; `frob next` still lists every gap.
    pub hints: Option<bool>,
}

// frob:ticket 01MAH1FX7SERRSB9Z7QG4HZ8V8
/// One `[adoption] skip` entry: a requirement waived, with the reason and the ticket it answers to.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, ConfigTable)]
#[config(table = "adoption.skip", inline, array)]
pub struct AdoptionSkip {
    /// The capability waived: a ladder predicate (`ci.runs_check`), a family (`model`) or `level` for a lowering.
    #[config(required)]
    pub capability: String,
    /// Why it is waived.
    #[config(required)]
    pub reason: String,
    /// The ticket the waiver answers to.
    #[config(required)]
    pub ticket: String,
}

/// A repository that declared an adoption level and no longer holds it.
///
/// With `[adoption] level = N` set, the rule fires once per predicate of levels 0 to N that no
/// longer holds (level 1 needs a CI workflow that runs `frob check`; level 2 needs the tickets branch
/// and a commit on the base ref that names a ticket; level 3 needs a grimble model that parses, owns
/// every walked file and passes `grimble check`; level 4 needs no standing evidence finding, no standing
/// vet finding and a clean, non-empty set of `frob:doc` bindings), and when the level is lower
/// at the working tree than at the `[check] base` ref, or removed. A level this frob cannot yet
/// evaluate fires too, so the declared level is never taken on trust. A repository with no
/// `[adoption]` level is never judged.
///
/// ## Remedy
///
/// Restore the named predicate with the command in the message. A predicate that cannot be
/// evaluated counts as unmet. Raising the level is free. A deliberate lowering, or a predicate
/// the repository chooses to skip, takes an `[adoption] skip` entry with a reason and a ticket that an independent
/// reviewer approved: `frob approve adopt:skip:CAP --reason R --ticket T` (class `adoption-waiver`, tier review).
/// Without all three the skip takes no effect and this rule still fires.
#[derive(Debug, Clone, Copy, Default, Rule)]
#[rule(
    id = "LADDER001",
    slug = "adoption-regressed",
    family = "LADDER",
    severity = Error,
    tier = Universal,
    scope = Repo,
    fix = Manual,
    version = 1
)]
pub struct Ladder001;

/// A machine predicate over repository facts, named in the finding that its failure raises.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Predicate {
    /// `frob.toml` parses (judged by loading it, so it holds whenever this rule runs).
    ConfigParses,
    /// Some workflow under `.github/workflows` runs `frob check`.
    CiRunsCheck,
    /// The tickets branch exists, locally or as the `origin` remote-tracking twin.
    TicketsBranch,
    /// Some recent commit on the base ref names a ticket (`frob land` is the landing path).
    LandUsed,
    /// At least one `.grmb` model exists and none is refused by the parser.
    ModelParses,
    /// No file in the walk is unowned by the model (no standing `SYS001`).
    ModelOwnsAll,
    /// `grimble check` leaves no standing Error finding.
    GrimbleCheckClean,
    /// No standing `VMOD` finding: every goal and scenario is bound to evidence.
    VmodelVerified,
    /// No standing `VET` finding: every locked dependency is vetted.
    VetClean,
    /// At least one `frob:doc` binding exists and no standing `DRIFT` finding.
    DriftRows,
}

impl Predicate {
    /// The predicate's name in `adoption.md`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::ConfigParses => "config.parses",
            Self::CiRunsCheck => "ci.runs_check",
            Self::TicketsBranch => "tickets.branch",
            Self::LandUsed => "land.used",
            Self::ModelParses => "model.parses",
            Self::ModelOwnsAll => "model.owns_all",
            Self::GrimbleCheckClean => "grimble.check_clean",
            Self::VmodelVerified => "vmodel.verified",
            Self::VetClean => "vet.clean",
            Self::DriftRows => "drift.rows",
        }
    }

    /// The fact that is missing and the command that restores it.
    #[must_use]
    pub fn restore(self) -> &'static str {
        match self {
            Self::ConfigParses => {
                "frob.toml no longer parses; fix it (`frob doctor` names the key)"
            }
            Self::CiRunsCheck => {
                "no CI workflow under .github/workflows runs `frob check`; `frob next --ci` prints the step to add"
            }
            Self::TicketsBranch => {
                "the tickets branch is missing or unreadable; `frob ticket branch init` creates or adopts it"
            }
            Self::LandUsed => {
                "no recent commit on the base ref names a ticket; land work with `frob land <ticket>` so the history records it"
            }
            Self::ModelParses => {
                "no .grmb model parses; `frob init --with grimble` drafts one, `grimble check` names a file the parser refuses"
            }
            Self::ModelOwnsAll => {
                "some file is owned by no model node (SYS001); add an `owns` glob for it, `grimble check --only SYS001` lists them"
            }
            Self::GrimbleCheckClean => {
                "`grimble check` reports an Error; fix it by code, `grimble check` lists each with its fix"
            }
            Self::VmodelVerified => {
                "a vmodel goal or scenario has no evidence bound to it (VMOD finding); `grimble check --only VMOD` lists each with its fix, bind it with `verified_by`"
            }
            Self::VetClean => {
                "a locked dependency is unvetted or carries an advisory (VET finding); `grimble vet` lists each, and `grimble tutorial vet` shows how to request vetting"
            }
            Self::DriftRows => {
                "no `frob:doc` binding exists, or one has drifted or dangles (DRIFT finding); bind modelled symbols to their docs, `frob stale` lists each with its fix"
            }
        }
    }

    /// Whether the predicate holds given the repository facts; one that cannot be evaluated does not hold.
    fn holds(self, facts: &Facts<'_>) -> bool {
        match self {
            Self::ConfigParses => true,
            Self::CiRunsCheck => gob_check::adoption::runs_frob_check(facts.workflows),
            Self::TicketsBranch => facts.tickets_branch,
            Self::LandUsed => facts.land_used,
            Self::ModelParses => facts.model.parses,
            Self::ModelOwnsAll => facts.model.owns_all,
            Self::GrimbleCheckClean => facts.model.check_clean,
            Self::VmodelVerified => facts.model.proof.vmodel_verified,
            Self::VetClean => facts.model.proof.vet_clean,
            Self::DriftRows => facts.drift_rows,
        }
    }
}

/// The predicates a repository at `level` must satisfy: those of every level up to and including it.
#[must_use]
pub fn predicates(level: u8) -> Vec<Predicate> {
    let mut out = vec![Predicate::ConfigParses];
    if level >= 1 {
        out.push(Predicate::CiRunsCheck);
    }
    if level >= 2 {
        out.push(Predicate::TicketsBranch);
        out.push(Predicate::LandUsed);
    }
    if level >= 3 {
        out.push(Predicate::ModelParses);
        out.push(Predicate::ModelOwnsAll);
        out.push(Predicate::GrimbleCheckClean);
    }
    if level >= 4 {
        out.push(Predicate::VmodelVerified);
        out.push(Predicate::VetClean);
        out.push(Predicate::DriftRows);
    }
    out
}

/// The repository facts the predicates read, gathered once.
struct Facts<'a> {
    /// The CI workflow files (path, text).
    workflows: &'a [(String, String)],
    /// `tickets.branch`.
    tickets_branch: bool,
    /// `land.used`.
    land_used: bool,
    /// The level 3 and 4 predicates read from the grimble run.
    model: ModelFacts,
    /// `drift.rows`.
    drift_rows: bool,
}

/// The level 3 and 4 predicates, read from one `grimble check` run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ModelFacts {
    /// `model.parses`.
    parses: bool,
    /// `model.owns_all`.
    owns_all: bool,
    /// `grimble.check_clean`.
    check_clean: bool,
    /// The level 4 proof predicates.
    proof: ProofFacts,
}

/// The level 4 predicates `vmodel.verified` and `vet.clean`, read from one `grimble check` run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ProofFacts {
    /// `vmodel.verified`.
    vmodel_verified: bool,
    /// `vet.clean`.
    vet_clean: bool,
}

impl ModelFacts {
    /// Every model predicate unmet: what a grimble run that cannot be made yields.
    const UNMET: Self = Self {
        parses: false,
        owns_all: false,
        check_clean: false,
        proof: ProofFacts {
            vmodel_verified: false,
            vet_clean: false,
        },
    };

    /// Every model predicate met: the value below level 3 (and 4), where none is read.
    const NOT_JUDGED: Self = Self {
        parses: true,
        owns_all: true,
        check_clean: true,
        proof: ProofFacts {
            vmodel_verified: true,
            vet_clean: true,
        },
    };
}

/// The id of the grimble rule that flags a walked file no node owns.
const UNOWNED_RULE: &str = "SYS001";

// frob:ticket 01MADSN5E16BKQXRY16NQCBRDF
/// The model facts of the file statuses (`parsed`, `opaque`, `refused`) and the standing findings
/// (rule id, whether Error) of one grimble run.
///
/// `model.parses` needs a model and no refused file (an `opaque` file is one the parser skipped on
/// purpose, so it is not a failure); `model.owns_all` is the absence of a standing `SYS001` of any
/// severity (it covers every walked file, a stricter reading than "top-level source dir");
/// `grimble.check_clean` is the absence of a standing Error. `vmodel.verified` and `vet.clean` are
/// the absence of any standing `VMOD` or `VET` finding of any severity (an Unresolved one
/// is an unmet claim, so it counts, stricter than `grimble.check_clean`).
fn model_facts_of(statuses: &[&str], findings: &[(&str, bool)]) -> ModelFacts {
    ModelFacts {
        parses: !statuses.is_empty() && !statuses.contains(&"refused"),
        owns_all: !findings.iter().any(|(rule, _)| *rule == UNOWNED_RULE),
        check_clean: !findings.iter().any(|(_, is_error)| *is_error),
        proof: ProofFacts {
            vmodel_verified: !findings.iter().any(|(rule, _)| rule.starts_with("VMOD")),
            vet_clean: !findings.iter().any(|(rule, _)| rule.starts_with("VET")),
        },
    }
}

// frob:ticket 01MADSN5E16BKQXRY16NQCBRDF
/// Run `grimble check` on `root` (VET001 and VET003 diff the lockfile against `base`) and read the
/// model facts; a run that fails leaves every one unmet.
fn model_facts(root: &Path, base: Option<&str>) -> ModelFacts {
    let opts = grimble_check::CheckOptions {
        skip_telemetry: true,
        base: base.map(str::to_owned),
        ..grimble_check::CheckOptions::default()
    };
    let run = match grimble_check::run(root, &opts) {
        Ok(run) => run,
        Err(err) => {
            tracing::warn!(%err, "LADDER001: grimble check could not run; levels 3 and 4 unmet");
            return ModelFacts::UNMET;
        }
    };
    let statuses: Vec<&str> = run.view.file_rows.iter().map(|r| r.status).collect();
    let findings: Vec<(&str, bool)> = run
        .report
        .findings
        .iter()
        .map(|f| (f.rule.as_str(), f.severity == Severity::Error))
        .collect();
    model_facts_of(&statuses, &findings)
}

/// The id prefix of the doc-binding drift rules.
const DRIFT_FAMILY: &str = "DRIFT";

// frob:ticket 01MADW6FRVTZN0QQQ2RADX9Y5C
/// Whether `drift.rows` holds: the number of `frob:doc` bindings and the ids of the standing rule
/// findings. Strict reading: at least one binding (no bindings is no proof of doc links) and no
/// `DRIFT` finding of any severity.
fn drift_rows_of(bindings: usize, rules: &[&str]) -> bool {
    bindings > 0 && !rules.iter().any(|r| r.starts_with(DRIFT_FAMILY))
}

// frob:ticket 01MADW6FRVTZN0QQQ2RADX9Y5C
/// Evaluate the doc-binding rules of `frob-ack` on `root`; collection that fails leaves it unmet.
fn drift_rows(root: &Path) -> bool {
    let inputs = match frob_ack::Inputs::collect(root) {
        Ok(inputs) => inputs,
        Err(err) => {
            tracing::warn!(%err, "LADDER001: doc bindings unreadable; level 4 unmet");
            return false;
        }
    };
    let found = frob_ack::check(&inputs);
    let rules: Vec<&str> = found.iter().map(|f| f.rule.as_str()).collect();
    drift_rows_of(inputs.docs.len(), &rules)
}

/// Most base-ref commits `land.used` looks through.
const LAND_SCAN_LIMIT: usize = 500;

/// Length of a ULID.
const ULID_LEN: usize = 26;

/// Whether `word` is a whole ULID (Crockford base32, uppercase).
fn is_ulid(word: &str) -> bool {
    word.len() == ULID_LEN
        && word.chars().all(|c| {
            c.is_ascii_digit() || (c.is_ascii_uppercase() && !matches!(c, 'I' | 'L' | 'O' | 'U'))
        })
}

/// Whether a commit `message` names a ticket: a ULID right after `ticket ` (any case, so `Frob-Ticket:` matches) or `~`.
fn names_ticket(message: &str) -> bool {
    // The subject is a commit message, not a source file, so the names avoid the source-text
    // vocabulary of the `needs = Lexical` ratchet (frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9).
    let mut prev = "";
    let mut unread = message;
    while let Some(start) = unread.find(|c: char| c.is_ascii_alphanumeric()) {
        let sep = &unread[..start];
        let from_word = &unread[start..];
        let end = from_word
            .find(|c: char| !c.is_ascii_alphanumeric())
            .unwrap_or(from_word.len());
        let word = &from_word[..end];
        if is_ulid(word) && (prev.eq_ignore_ascii_case("ticket") || sep.ends_with('~')) {
            return true;
        }
        prev = word;
        unread = &from_word[end..];
    }
    false
}

/// `tickets.branch`: the ledger ref resolves locally or as its `origin` twin; unreadable config or git is unmet.
fn tickets_branch_exists(root: &Path) -> bool {
    let Ok(repo) = gob_git::Repo::discover_shared(root) else {
        return false;
    };
    let Ok(cfg) = frob_ledger::config::load_ledger_config(root) else {
        return false;
    };
    let ledger =
        frob_ledger::Ledger::open(repo, cfg, std::sync::Arc::new(gob_time::SystemClock::pin()));
    if ledger.ledger_ref().is_ok() {
        return true;
    }
    let configured = match ledger.config().mode {
        frob_ledger::RefMode::Orphan => ledger.config().branch.clone(),
        _ => ledger.config().ref_name.clone(),
    };
    let short = configured
        .strip_prefix("refs/heads/")
        .unwrap_or(&configured);
    ledger
        .repo()
        .rev_parse(&format!("refs/remotes/origin/{short}"))
        .is_ok()
}

/// `land.used`: a commit among the newest [`LAND_SCAN_LIMIT`] of `base_ref` names a ticket; a git failure is unmet.
fn land_used(root: &Path, base_ref: &str) -> bool {
    let Ok(repo) = gob_git::Repo::discover_shared(root) else {
        return false;
    };
    let max = format!("--max-count={LAND_SCAN_LIMIT}");
    let cwd = repo.work_dir().unwrap_or_else(|| repo.common_dir());
    let opts = gob_git::GitOpts::with_timeout(std::time::Duration::from_secs(30));
    let Ok(run) = repo.git(
        cwd,
        &["log", "--no-color", &max, "--format=%B%x1e", base_ref],
        &opts,
    ) else {
        return false;
    };
    run.ok() && run.stdout.split('\u{1e}').any(names_ticket)
}

/// The `[adoption] level` in a `frob.toml` text, `None` when absent or not a small integer.
fn level_in(text: &str) -> Option<u8> {
    let table: toml::Table = text.parse().ok()?;
    let level = table
        .get("adoption")?
        .as_table()?
        .get("level")?
        .as_integer()?;
    u8::try_from(level).ok()
}

/// The `[adoption] level` committed at `base_ref`, `None` when the ref has no `frob.toml` or no level.
fn base_level(root: &Path, base_ref: &str) -> Option<u8> {
    let repo = gob_git::Repo::discover_shared(root).ok()?;
    let bytes = repo
        .read_blob_at_capped(base_ref, "frob.toml", gob_fs::MAX_CONFIG_BYTES)
        .inspect_err(|err| tracing::debug!(%err, base_ref, "no frob.toml at the base ref"))
        .ok()
        .flatten()?;
    level_in(&String::from_utf8(bytes).ok()?)
}

fn rule_id() -> RuleId {
    Ladder001
        .meta()
        .rule_id()
        .unwrap_or_else(|e| unreachable!("derive validates the id: {e}"))
}

/// The messages of every way the repository at `root` falls short of its declared level.
///
/// `head` is the working-tree level, `base` the level at the base ref, `facts` what the predicates read.
#[cfg(test)]
fn problems(head: Option<u8>, base: Option<u8>, facts: &Facts<'_>) -> Vec<String> {
    problems_waived(head, base, facts, None)
}

// frob:ticket 01MAH1FX7SERRSB9Z7QG4HZ8V8
/// [`problems`] with the live waivers of `judge` applied: a waived predicate or a waived lowering is not reported.
fn problems_waived(
    head: Option<u8>,
    base: Option<u8>,
    facts: &Facts<'_>,
    judge: Option<&gob_check::adoption_state::Judge>,
) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(was) = base
        && head.is_none_or(|now| now < was)
        && !judge.is_some_and(|j| j.level_waived(was, head))
    {
        let now = head.map_or("removed".to_owned(), |n| format!("lowered to {n}"));
        out.push(format!(
            "`[adoption] level` was {was} at the base ref and is {now}; the ratchet only goes up, and a deliberate lowering needs an approved waiver (`frob approve adopt:skip:level --reason R --ticket T`, then list it under `[adoption] skip`)"
        ));
    }
    let Some(level) = head else {
        return out;
    };
    if level > MAX_LEVEL {
        out.push(format!(
            "`[adoption] level = {level}` needs predicates this frob does not evaluate yet (highest evaluable level: {MAX_LEVEL}); declare {MAX_LEVEL} or lower so the file never claims more than is checked"
        ));
        return out;
    }
    for p in predicates(level) {
        if !p.holds(facts) && !judge.is_some_and(|j| j.waives(p.name())) {
            out.push(format!(
                "`[adoption] level = {level}` is declared but `{}` no longer holds: {}",
                p.name(),
                format!(
                    "{}; or waive it with an approved skip: `frob approve adopt:skip:{} --reason R --ticket T`",
                    p.restore(),
                    p.name()
                )
            ));
        }
    }
    out
}

// frob:ticket 01MA5YTQZEBNDMWWPB52CKJ3GH
// frob:ticket 01MADW6FRVTZN0QQQ2RADX9Y5C
// frob:ticket 01MAH1FX7SERRSB9Z7QG4HZ8V8
/// The `LADDER001` messages of the repository at `root` against `base_ref` (the `[check] base` when `None`).
///
/// Empty when the repository declares no level or its `[adoption]` table cannot be read. `frob check`
/// turns each into a finding; `frob next` lists them as regressions.
#[must_use]
pub fn regressions(root: &Path, base_ref: Option<&str>) -> Vec<String> {
    let head = match gob_config::load::<AdoptionTable>(root, "frob") {
        Ok(t) => t.value.level,
        Err(err) => {
            tracing::warn!(%err, "LADDER001: [adoption] unreadable; not judged");
            return Vec::new();
        }
    };
    let base_ref = base_ref.map_or_else(
        || gob_check::CheckTable::load(root, "frob").map_or_else(|_| "main".to_owned(), |t| t.base),
        str::to_owned,
    );
    let base = base_level(root, &base_ref);
    let workflows = gob_check::adoption::read_workflows(root);
    let level = head.unwrap_or(0);
    let facts = Facts {
        workflows: &workflows,
        tickets_branch: level < 2 || tickets_branch_exists(root),
        land_used: level < 2 || land_used(root, &base_ref),
        model: if (3..=MAX_LEVEL).contains(&level) {
            model_facts(root, (level >= 4).then_some(base_ref.as_str()))
        } else {
            ModelFacts::NOT_JUDGED
        },
        drift_rows: level < 4 || drift_rows(root),
    };
    tracing::debug!(?head, ?base, base_ref, "ladder judged");
    let judge = gob_check::adoption_state::Judge::load(root);
    problems_waived(head, base, &facts, Some(&judge))
}

/// The one-line offer of the next adoption level: the command that raises the declared level by one, or
/// the opt-in command when none is declared; `None` at the highest level this frob evaluates.
// frob:ticket 01MADRJ4P8JT1P0Y4TCX9PQVK6
#[must_use]
pub fn next_level_hint(root: &Path) -> Option<String> {
    let declared = gob_config::load::<AdoptionTable>(root, "frob")
        .ok()?
        .value
        .level;
    let next = declared.map_or(0, |l| l.saturating_add(1));
    if next > MAX_LEVEL {
        return None;
    }
    let state = declared.map_or_else(
        || "none declared".to_owned(),
        |l| format!("level {l} of {MAX_LEVEL}"),
    );
    Some(format!(
        "adoption: {state}; next: frob config sync --adoption-level {next} (frob tutorial ratchet)"
    ))
}

// frob:ticket 01MA5YTQZEBNDMWWPB52CKJ3GH
/// The `LADDER001` findings of the repository at `root` against `base_ref`.
pub(crate) fn findings(
    snap: &Snapshot<Frob>,
    files: &mut FileInterner,
    base_ref: Option<&str>,
) -> Vec<Finding> {
    let file = files.intern("frob.toml");
    let span = Span::new(file, TextRange::empty(TextSize::new(0)));
    regressions(&snap.core.root, base_ref)
        .into_iter()
        .map(|msg| {
            Finding::new(
                rule_id(),
                Severity::Error,
                Some(span),
                msg,
                "adoption.level",
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ci(text: &str) -> Vec<(String, String)> {
        vec![(".github/workflows/ci.yml".to_owned(), text.to_owned())]
    }

    fn facts(workflows: &[(String, String)], tickets_branch: bool, land_used: bool) -> Facts<'_> {
        Facts {
            workflows,
            tickets_branch,
            land_used,
            model: ModelFacts::NOT_JUDGED,
            drift_rows: true,
        }
    }

    /// A directory (no git repository) whose `frob.toml` declares `[adoption] level = <level>`,
    /// with `.github/workflows/ci.yml` holding `workflow` when given.
    fn declaring(level: u8, workflow: Option<&str>) -> tempfile::TempDir {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::write(
            dir.path().join("frob.toml"),
            format!("[adoption]\nlevel = {level}\n"),
        )
        .expect("frob.toml");
        if let Some(text) = workflow {
            let wf = dir.path().join(".github/workflows");
            std::fs::create_dir_all(&wf).expect("workflows dir");
            std::fs::write(wf.join("ci.yml"), text).expect("ci.yml");
        }
        dir
    }

    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    // frob:tests crates/frob-check/src/ladder.rs::regressions
    #[test]
    fn a_declared_level_one_without_the_check_step_is_a_regression() {
        let dir = declaring(1, Some("run: cargo test\n"));
        let found = regressions(dir.path(), Some("main"));
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains("ci.runs_check"), "{found:?}");
    }

    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    // frob:tests crates/frob-check/src/ladder.rs::regressions
    #[test]
    fn a_declared_level_one_with_the_check_step_holds() {
        let dir = declaring(1, Some("run: frob check\n"));
        assert!(regressions(dir.path(), Some("main")).is_empty());
    }

    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    // frob:tests crates/frob-check/src/ladder.rs::regressions
    #[test]
    fn a_repository_level_this_frob_cannot_evaluate_is_refused() {
        let dir = declaring(MAX_LEVEL + 1, None);
        let found = regressions(dir.path(), None);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains("does not evaluate"), "{found:?}");
    }

    // frob:tests crates/frob-check/src/ladder.rs::level_in
    #[test]
    fn the_level_is_read_from_the_adoption_table() {
        assert_eq!(level_in("[adoption]\nlevel = 1\n"), Some(1));
        assert_eq!(level_in("[check]\nbase = \"main\"\n"), None);
        assert_eq!(level_in("[adoption]\nlevel = -1\n"), None);
        assert_eq!(level_in("not toml ["), None);
    }

    // frob:tests crates/frob-check/src/ladder.rs::problems
    #[test]
    fn a_repository_without_a_level_is_never_judged() {
        assert!(problems(None, None, &facts(&[], false, false)).is_empty());
    }

    // frob:tests crates/frob-check/src/ladder.rs::problems
    #[test]
    fn level_zero_holds_without_ci_and_level_one_needs_the_check_step() {
        assert!(problems(Some(0), None, &facts(&[], false, false)).is_empty());
        let missing = problems(Some(1), None, &facts(&ci("run: cargo test"), false, false));
        assert_eq!(missing.len(), 1);
        assert!(missing[0].contains("ci.runs_check"), "{missing:?}");
        assert!(problems(Some(1), None, &facts(&ci("run: frob check"), false, false)).is_empty());
    }

    // frob:tests crates/frob-check/src/ladder.rs::problems
    #[test]
    fn lowering_or_removing_the_level_against_the_base_is_a_regression() {
        let green_ci = ci("run: frob check");
        let green = facts(&green_ci, false, false);
        assert_eq!(problems(Some(0), Some(1), &green).len(), 1);
        assert_eq!(problems(None, Some(0), &green).len(), 1);
        assert!(problems(Some(1), Some(0), &green).is_empty());
        assert!(problems(Some(1), Some(1), &green).is_empty());
    }

    // frob:tests crates/frob-check/src/ladder.rs::problems
    #[test]
    fn a_level_this_frob_cannot_evaluate_is_refused() {
        let found = problems(
            Some(MAX_LEVEL + 1),
            None,
            &facts(&ci("run: frob check"), true, true),
        );
        assert_eq!(found.len(), 1);
        assert!(found[0].contains("does not evaluate"), "{found:?}");
    }

    // frob:tests crates/frob-check/src/ladder.rs::problems
    #[test]
    fn level_two_needs_the_tickets_branch_and_a_landed_ticket() {
        let wf = ci("run: frob check");
        assert!(problems(Some(2), None, &facts(&wf, true, true)).is_empty());
        let no_branch = problems(Some(2), None, &facts(&wf, false, true));
        assert_eq!(no_branch.len(), 1);
        assert!(no_branch[0].contains("tickets.branch"), "{no_branch:?}");
        let no_land = problems(Some(2), None, &facts(&wf, true, false));
        assert_eq!(no_land.len(), 1);
        assert!(no_land[0].contains("land.used"), "{no_land:?}");
        // Level 2 includes the level 1 predicate.
        assert_eq!(problems(Some(2), None, &facts(&[], true, true)).len(), 1);
    }

    // frob:ticket 01MADSN5E16BKQXRY16NQCBRDF
    // frob:tests crates/frob-check/src/ladder.rs::model_facts_of
    #[test]
    fn a_model_with_a_refused_file_or_none_does_not_parse() {
        assert!(model_facts_of(&["parsed", "opaque"], &[]).parses);
        assert!(!model_facts_of(&[], &[]).parses);
        assert!(!model_facts_of(&["parsed", "refused"], &[]).parses);
    }

    // frob:ticket 01MADSN5E16BKQXRY16NQCBRDF
    // frob:tests crates/frob-check/src/ladder.rs::model_facts_of
    #[test]
    fn an_unowned_file_breaks_ownership_whatever_its_severity() {
        assert!(model_facts_of(&["parsed"], &[("MDL001", false)]).owns_all);
        assert!(!model_facts_of(&["parsed"], &[("SYS001", false)]).owns_all);
    }

    // frob:ticket 01MADSN5E16BKQXRY16NQCBRDF
    // frob:tests crates/frob-check/src/ladder.rs::model_facts_of
    #[test]
    fn only_a_standing_error_breaks_the_grimble_check() {
        assert!(model_facts_of(&["parsed"], &[("MDL001", false)]).check_clean);
        assert!(!model_facts_of(&["parsed"], &[("MDL001", true)]).check_clean);
    }

    // frob:ticket 01MADW6FRVTZN0QQQ2RADX9Y5C
    // frob:tests crates/frob-check/src/ladder.rs::model_facts_of
    #[test]
    fn a_standing_evidence_or_vet_finding_of_any_severity_breaks_its_predicate() {
        let clean = model_facts_of(&["parsed"], &[("MDL001", false)]);
        assert!(clean.proof.vmodel_verified && clean.proof.vet_clean);
        assert!(
            !model_facts_of(&["parsed"], &[("VMOD021", false)])
                .proof
                .vmodel_verified
        );
        assert!(
            model_facts_of(&["parsed"], &[("VET001", false)])
                .proof
                .vmodel_verified
        );
        assert!(
            !model_facts_of(&["parsed"], &[("VET003", false)])
                .proof
                .vet_clean
        );
    }

    // frob:ticket 01MADW6FRVTZN0QQQ2RADX9Y5C
    // frob:tests crates/frob-check/src/ladder.rs::drift_rows_of
    #[test]
    fn doc_links_need_a_binding_and_no_drift() {
        assert!(drift_rows_of(1, &["AFFECT001"]));
        assert!(!drift_rows_of(0, &[]));
        assert!(!drift_rows_of(2, &["DRIFT002"]));
    }

    // frob:ticket 01MADW6FRVTZN0QQQ2RADX9Y5C
    // frob:tests crates/frob-check/src/ladder.rs::problems
    #[test]
    fn level_four_names_each_unmet_proof_predicate() {
        let wf = ci("run: frob check");
        let mut f = facts(&wf, true, true);
        f.model = ModelFacts::UNMET;
        f.model.parses = true;
        f.model.owns_all = true;
        f.model.check_clean = true;
        f.drift_rows = false;
        let found = problems(Some(4), None, &f);
        assert_eq!(found.len(), 3, "{found:?}");
        assert!(found[0].contains("vmodel.verified"), "{found:?}");
        assert!(found[1].contains("vet.clean"), "{found:?}");
        assert!(found[2].contains("drift.rows"), "{found:?}");
        assert!(problems(Some(4), None, &facts(&wf, true, true)).is_empty());
    }

    // frob:ticket 01MADSN5E16BKQXRY16NQCBRDF
    // frob:tests crates/frob-check/src/ladder.rs::problems
    #[test]
    fn level_three_names_each_unmet_model_predicate() {
        let wf = ci("run: frob check");
        let mut f = facts(&wf, true, true);
        f.model = ModelFacts::UNMET;
        let found = problems(Some(3), None, &f);
        assert_eq!(found.len(), 3, "{found:?}");
        assert!(found[0].contains("model.parses"), "{found:?}");
        assert!(found[1].contains("model.owns_all"), "{found:?}");
        assert!(found[2].contains("grimble.check_clean"), "{found:?}");
        f.model = ModelFacts::NOT_JUDGED;
        assert!(problems(Some(3), None, &f).is_empty());
    }

    /// A judge whose `frob.toml` skips `capability` and whose lock holds an approval of those terms by `approver`.
    fn judge_skipping(capability: &str, approver: &str) -> gob_check::adoption_state::Judge {
        use gob_check::adoption_state as st;
        let toml = format!(
            "[adoption]\nskip = [{{ capability = \"{capability}\", reason = \"no CI here\", ticket = \"T1\" }}]\n"
        );
        let skip = &st::skips_in(&toml)[0];
        let mut row = st::dismissal_row("ADOPT001", skip.fingerprint(), "x", None, approver, "t");
        row.subject = st::waiver_subject(capability);
        row.claim = st::claim_of(&row.subject);
        row.class = st::WAIVER_CLASS.to_owned();
        row.tier = gob_lock::Tier::Review;
        row.adoption = Some(gob_lock::AdoptionNote {
            reason: "no CI here".to_owned(),
            until: None,
            ticket: Some("T1".to_owned()),
        });
        st::Judge {
            toml,
            rows: vec![row],
            policy: st::policy_in("[evidence]\nattesters = [\"rev@x\"]\n"),
            authors: ["human:auth@x".to_owned()].into(),
        }
    }

    // frob:ticket 01MAH1FX7SERRSB9Z7QG4HZ8V8
    // frob:tests crates/frob-check/src/ladder.rs::problems_waived
    #[test]
    fn an_independently_approved_skip_waives_a_predicate_and_a_lowering() {
        let wf = ci("run: cargo test\n");
        let f = facts(&wf, true, true);
        let open = problems_waived(Some(1), None, &f, None);
        assert!(open.iter().any(|m| m.contains("ci.runs_check")), "{open:?}");
        assert!(open[0].contains("frob approve adopt:skip:ci.runs_check"), "{open:?}");
        let waived = judge_skipping("ci", "human:rev@x");
        assert!(problems_waived(Some(1), None, &f, Some(&waived)).is_empty());
        // the author approving their own skip, or a skip of another capability, waives nothing
        let selfish = judge_skipping("ci", "human:auth@x");
        assert!(!problems_waived(Some(1), None, &f, Some(&selfish)).is_empty());
        let other = judge_skipping("vet", "human:rev@x");
        assert!(!problems_waived(Some(1), None, &f, Some(&other)).is_empty());
        // a lowering is waived only by the `level` capability naming exactly that step
        assert_eq!(problems_waived(Some(0), Some(2), &f, None).len(), 1);
        assert!(problems_waived(Some(0), Some(2), &f, Some(&waived)).len() == 1);
    }

    // frob:tests crates/frob-check/src/ladder.rs::names_ticket
    #[test]
    fn a_commit_names_a_ticket_by_ulid_after_ticket_or_tilde() {
        let id = "01MA567V9PQ0KZY3ARC2VS2NWF";
        assert!(names_ticket(&format!("feat: x (ticket {id})")));
        assert!(names_ticket(&format!("x\n\nFrob-Ticket: {id}")));
        assert!(names_ticket(&format!("x ~{id}")));
        assert!(!names_ticket(&format!("x {id}")));
        assert!(!names_ticket("ticket 123"));
        assert!(!names_ticket("fix: plain commit"));
    }

    // frob:tests crates/frob-check/src/ladder.rs::next_level_hint
    #[test]
    fn the_hint_names_the_next_level() {
        let dir = declaring(0, None);
        let hint = next_level_hint(dir.path()).expect("hint");
        assert!(hint.contains("--adoption-level 1"), "{hint}");
    }

    // frob:tests crates/frob-check/src/ladder.rs::next_level_hint
    #[test]
    fn the_hint_stops_at_the_highest_level() {
        let top = declaring(MAX_LEVEL, None);
        assert_eq!(next_level_hint(top.path()), None);
    }
}
