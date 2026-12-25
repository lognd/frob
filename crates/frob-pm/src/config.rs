//! The `[pm]`, `[pm.wip]` and `[pm.classes]` config tables: the scrumban policies of `pm-and-releases.md` section 12 as knobs.
//!
//! Every knob is materialized by `frob init` (docs/design/shared/architecture.md section 1.6), so a
//! repository sees its own process policy and nothing is silently inherited.
//! This module only declares and loads the knobs; the tickets that enforce them
//! (repository WIP limit, PM033 replenish, cycles) read [`PmConfig`].
// frob:ticket 01M4069R19D2KZENDGEH83JZSW

use gob_path::Shown;
use std::fmt;
use std::path::Path;
use std::str::FromStr;

use frob_ledger::model::{PointScale, TicketType};
use gob_config::{ConfigError, ConfigTable};
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};

/// The product whose `frob.toml` carries the tables.
const PRODUCT: &str = "frob";

/// Declare a closed set of knob names: serialization, schema, `FromStr` and a deserializer whose refusal names the nearest valid name.
macro_rules! knob_names {
    ($(#[$meta:meta])* $name:ident, $what:literal, { $($(#[$vmeta:meta])* $variant:ident => $text:literal),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, JsonSchema)]
        pub enum $name {
            $($(#[$vmeta])* #[serde(rename = $text)] $variant),+
        }

        impl $name {
            /// Every known name, in declaration order.
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];

            /// The name as written in `frob.toml`.
            pub const fn as_str(self) -> &'static str {
                match self { $(Self::$variant => $text),+ }
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.as_str())
            }
        }

        impl FromStr for $name {
            type Err = String;

            fn from_str(s: &str) -> Result<Self, String> {
                if let Some(v) = Self::ALL.iter().find(|v| v.as_str() == s) {
                    return Ok(*v);
                }
                tracing::warn!(kind = $what, name = s, "unknown pm config name");
                let known = Self::ALL.iter().map(|v| v.as_str()).collect::<Vec<_>>();
                let hint = nearest(s, &known)
                    .map_or_else(String::new, |n| format!("; did you mean `{n}`?"));
                Err(format!("unknown {} `{s}`{hint} (known: {})", $what, known.join(", ")))
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                let s = String::deserialize(d)?;
                s.parse().map_err(serde::de::Error::custom)
            }
        }
    };
}

/// The candidate within a sane edit distance of `name`, if any.
fn nearest(name: &str, candidates: &[&str]) -> Option<String> {
    let limit = (name.len() / 2).max(2);
    candidates
        .iter()
        .map(|c| (strsim::levenshtein(name, c), *c))
        .filter(|(d, _)| *d <= limit)
        .min_by_key(|(d, _)| *d)
        .map(|(_, c)| c.to_owned())
}

knob_names! {
    /// How work is assigned: only `rank` exists (pull from `doable`, highest rank first).
    Pull, "pull policy", {
        /// Take the highest-ranked doable ticket; nobody is assigned work they did not pull.
        Rank => "rank",
    }
}

knob_names! {
    /// A predicate of the definition of ready (checked on the move to `ready` and by `doable`).
    ReadyRequirement, "ready requirement", {
        /// The story carries a value statement, or the objective is qualified.
        StoryOrObjectiveQualified => "story_or_objective_qualified",
        /// At least one acceptance criterion exists.
        Criteria => "criteria",
        /// The ticket is sized.
        Points => "points",
        /// The ticket declares a scope.
        Scope => "scope",
        /// The ticket has a parent.
        Parent => "parent",
    }
}

knob_names! {
    /// A predicate of the definition of done (checked on close and land).
    DoneRequirement, "done requirement", {
        /// Every acceptance criterion is bound to passing evidence.
        CriteriaEvidenced => "criteria_evidenced",
        /// An objective ticket's measured target is met.
        ObjectiveTargetMet => "objective_target_met",
        /// Docs were touched, or the exception is recorded.
        DocsTouchedOrExcepted => "docs_touched_or_excepted",
        /// No child ticket is still open.
        NoOpenChildren => "no_open_children",
        /// A changelog fragment exists (REL003).
        ChangelogFragment => "changelog_fragment",
    }
}

impl DoneRequirement {
    /// The requirements enabled by default: the ones the close guard can evaluate today.
    pub const DEFAULT: &'static [Self] = &[
        Self::CriteriaEvidenced,
        Self::NoOpenChildren,
        Self::ChangelogFragment,
    ];
}

/// Scrumban policies: pull order, definitions of ready and done, cadence and capacity statistics.
#[derive(Debug, Clone, ConfigTable)]
#[config(table = "pm", materialize)]
pub struct PmTable {
    /// Deprecated no-op: every PM rule is now an Error, so strict changes nothing; still accepted and logs a deprecation WARN when true. Remove it from config.
    #[config(default = false, enforcement)]
    pub strict: bool,
    /// Pull policy; `rank` takes the highest-ranked doable ticket, the only policy so far and the scrumban default.
    #[config(default = Pull::Rank, enforcement)]
    pub pull: Pull,
    /// Replenishment order point: PM033 advises planning when ready tickets fall below this (default twice the repository WIP limit, so the queue never starves a full WIP).
    #[config(default = 4, enforcement)]
    pub ready_min: u32,
    /// Definition of ready: predicates a ticket must satisfy to enter `ready`; the default is the full list of pm-and-releases.md section 4 so no ill-formed goal is pulled.
    #[config(default = ReadyRequirement::ALL.to_vec(), enforcement)]
    pub ready_requires: Vec<ReadyRequirement>,
    /// Definition of done: predicates checked on close and land; the default lists the three evaluable ones (`criteria_evidenced`, `no_open_children`, `changelog_fragment`); `docs_touched_or_excepted` and `objective_target_met` exist but refuse as Unresolved until they can be evaluated, so listing them is an explicit choice.
    #[config(default = DoneRequirement::DEFAULT.to_vec(), enforcement)]
    pub done_requires: Vec<DoneRequirement>,
    /// Ticket types the `changelog_fragment` requirement (close guard and REL003) does not ask for a fragment: an epic is closed by its children and a docs change rarely has a user-visible effect, so both default to exempt; list `[]` to require a fragment for every type, and a ticket of an exempt type that carries a fragment still has it validated.
    #[config(default = vec![TicketType::Epic, TicketType::Docs], enforcement)]
    pub changelog_exempt_types: Vec<TicketType>,
    /// Ticket types whose `changelog_fragment` requirement is satisfied without a fragment when the ticket branch's diff against the base touches only test files (a `tests/` directory, or a Python, TypeScript or C# test file); the default `[]` asks every such ticket for a fragment, `["chore"]` waives it for test-only chores. An empty diff, a diff that also touches any other file, or a missing ticket branch never qualifies, and a fragment the ticket does carry is still validated.
    #[config(default = Vec::<TicketType>::new(), enforcement)]
    pub changelog_tests_only_types: Vec<TicketType>,
    /// Days per cycle when a cycle is created without an explicit end; one week is the usual scrumban review cadence.
    #[config(default = 7, enforcement)]
    pub cycle_days: u32,
    /// Completed cycles needed before capacity and forecasts are enforced; below it they report Unresolved, so a fresh repository never needs an over-commit.
    #[config(default = 3, enforcement)]
    pub min_history: u32,
    /// Safety factor k in `capacity = rolling_mean - k * stddev` for cycle commitment; 0.5 trades a little throughput for commitments that are usually met.
    #[config(default = 0.5, enforcement)]
    pub capacity_k: f64,
    /// Sprint gate: while a cycle is active, `work` and `start` refuse a ticket that is not a member of it (`E-PM-NOT-IN-CYCLE`) unless it is expedite or started with `--unplanned --reason`, which assigns it to the cycle as a recorded over-commit; with no active cycle the gate is silent, so it defaults on.
    #[config(default = true, enforcement)]
    pub sprint_gate: bool,
    /// Largest story in points that PM006 accepts; 8 keeps a story finishable within a cycle, 0 turns the check off.
    #[config(default = 8, enforcement)]
    pub max_story_points: u32,
    /// Which point values a ticket may be entered with: `fibonacci` (1, 2, 3, 5, 8, 13) or `integer` (any whole number from 1); a parent with pointed children derives its points from them either way.
    #[config(default = PointScale::Fibonacci, enforcement)]
    pub point_scale: PointScale,
}

impl PmTable {
    // frob:ticket 01M4KS76RYYQ9Z3YFQA11PE6E1
    /// Whether tickets of `ty` skip `changelog_fragment` when their diff touches only tests (`[pm] changelog_tests_only_types`).
    #[must_use]
    pub fn changelog_tests_only(&self, ty: TicketType) -> bool {
        self.changelog_tests_only_types.contains(&ty)
    }

    /// Whether tickets of `ty` are exempt from `changelog_fragment` (`[pm] changelog_exempt_types`).
    #[must_use]
    pub fn changelog_exempt(&self, ty: TicketType) -> bool {
        self.changelog_exempt_types.contains(&ty)
    }
}

/// Work-in-progress limits (`[pm.wip]`); 0 turns a limit off.
#[derive(Debug, Clone, ConfigTable)]
#[config(table = "pm.wip", materialize)]
pub struct PmWipTable {
    /// Most tickets one holder (actor plus worktree path) may have in progress; 1 makes an agent finish before starting another, 0 is off.
    #[config(default = 1, enforcement)]
    pub in_progress_per_identity: u32,
    /// Most tickets in progress in the repository at once, sized to what the machine can build; the default 2 matches the two-builder rule, and 0 is off.
    #[config(default = 2, enforcement)]
    pub in_progress: u32,
    /// Most finished tickets (every criterion bound, evidence passing) waiting to land at once; they leave the `in_progress` count so serial lands do not starve new work, and 0 leaves this column unlimited.
    #[config(default = 0, enforcement)]
    pub ready: u32,
}

/// Classes of service (`[pm.classes]`).
#[derive(Debug, Clone, ConfigTable)]
#[config(table = "pm.classes", materialize)]
pub struct PmClassesTable {
    /// Expedite tickets that may exceed the repository WIP limit at once; 1 lets one critical fix through without opening the floodgates.
    #[config(default = 1, enforcement)]
    pub expedite_max: u32,
    /// Largest share (0.0 to 1.0) of a cycle's points that intangible work (chores, debt) may take; reserved: nothing reads it yet (rule PM035 is designed, not built); 0.2 keeps upkeep from crowding out features.
    #[config(default = 0.2, enforcement)]
    pub intangible_share: f64,
}

/// Ticket aging limits in days per category (`[pm.max_age_days]`); 0 turns a limit off.
// frob:ticket 01M4CT0AF76FJTWFG10SKXJZAZ
#[derive(Debug, Clone, ConfigTable)]
#[config(table = "pm.max_age_days", materialize)]
pub struct PmMaxAgeTable {
    /// Days a ticket may stay in progress before PM008 fires; 3 keeps work from lingering, 0 is off.
    #[config(default = 3, enforcement)]
    pub in_progress: u32,
    /// Days a ticket may wait in the ready queue (`todo`) before PM008 fires; 30 retires stale intentions, 0 is off.
    #[config(default = 30, enforcement)]
    pub ready: u32,
}

// frob:ticket 01MAMTBJY0NAWRXJKN6Y06DS7C
/// Evidence floors (`[pm.evidence]`): how strong a class of evidence each criterion needs before its ticket may close (evidence-classes.md section 3.3).
#[derive(Debug, Clone, ConfigTable)]
#[config(table = "pm.evidence", materialize)]
pub struct PmEvidenceTable {
    /// Largest task or invariant, in points, whose free-form criteria may close on `landed` evidence (the change is on the base) and whose Given/When/Then criteria may close on an attestation; larger or unpointed ones need `attested` and `measured`; 0 lets none. The points counted are the largest the ticket has had since triage, so re-pointing lowers nothing.
    #[config(default = 2, enforcement)]
    pub landed_max_points: u32,
    // frob:ticket 01MAMTBM969N4SD4CW62M8SCPG
    /// Most tests a record may offer for a criterion and still be tied to the change through the selection graph; a record over more tests meets the tie check (M3) only through a test defined in the ticket's own diff or carrying a `frob:tests` directive naming what the diff touched. 50 keeps a whole-suite run from standing in for the change.
    #[config(default = 50, enforcement)]
    pub max_tests_per_criterion: u32,
    // frob:ticket 01MAMTBNNEKD7BRJSB81G4J6DE
    /// Run-summary sources `--from-summary` may bind from (`local`, `train`, `ci`); a summary written by another source is refused with E-EVIDENCE-SUMMARY-SOURCE. Read from the base ref, so a branch cannot widen it for itself.
    #[config(default = vec!["local".to_owned(), "train".to_owned(), "ci".to_owned()], enforcement)]
    pub summary_sources: Vec<String>,
    // frob:ticket 01MAMTBQ1PC6MBZYSX7N3R3DHS
    /// Ticket types that must name a regression test to close `fixed` or `done`: a measured record offered for one of their criteria has to carry a `[regression]` block (`E-DONE-REGRESSION-MISSING` otherwise), unless the close is waived with `--no-regression KIND --reason TEXT`. List `[]` to ask no type. Read from the base ref, so a branch cannot narrow it for itself.
    #[config(default = vec![TicketType::Bug, TicketType::Incident], enforcement)]
    pub regression_types: Vec<TicketType>,
    // frob:ticket 01MAMTBQ1PC6MBZYSX7N3R3DHS
    // frob:ticket 01MAMTBQPNCVPV8VXC7TCQMY59
    /// Tier of regression evidence those types need: `fails-before` (the shipped default: the named test also fails on the before tree, the tip with the ticket's non-test hunks reverted, proven by `frob test prove`), `added` (the named test is added or changed by the ticket's diff and passes; static) or `off`. An unrecognised value is read as `fails-before`: unknown fails closed.
    #[config(default = "fails-before".to_owned(), enforcement)]
    pub regression: String,
    // frob:ticket 01MAMTBQPNCVPV8VXC7TCQMY59
    /// What `frob test prove` does when the before tree cannot be measured (it does not build, a hunk does not revert, or the test is absent there): `added` (the shipped default) records the static tier `added` with the outcome kept, `none` leaves only the `--no-regression` waiver. A test that runs and passes on the before tree is always refused. Read from the base ref.
    #[config(default = "added".to_owned(), enforcement)]
    pub regression_fallback: String,
    // frob:ticket 01MAMTBRC743WJYJW76RB1K4R0
    /// Ticket types whose waivers (`--no-evidence` and `--no-regression`) need an independent verdict before the close: a listed reviewer agent, never an author of the ticket's files, judges the waiver through `frob ticket evidence waive` (`E-DONE-WAIVER-UNREVIEWED` otherwise). List `[]` to ask no type. Read from the base ref, so a branch cannot narrow it for itself.
    #[config(default = vec![TicketType::Bug, TicketType::Incident, TicketType::Security], enforcement)]
    pub waiver_review: Vec<TicketType>,
    // frob:ticket 01MAMTBTDY4G28K0HCPZF83N2B
    /// `PM052`: the largest share (0 to 1) of the last `share_window` leased closes whose weakest criterion is `landed`; above it the rule fires. 0.3 keeps most closes on a test or a review.
    #[config(default = 0.3, enforcement)]
    pub max_landed_share: f64,
    // frob:ticket 01MAMTBTDY4G28K0HCPZF83N2B
    /// `PM053`: the largest share (0 to 1) of the last `share_window` leased closes closed on a waiver (`--no-evidence`, `--no-regression`); above it the rule fires. 0.05 allows about one waiver in twenty.
    #[config(default = 0.05, enforcement)]
    pub max_waived_share: f64,
    // frob:ticket 01MAMTBTDY4G28K0HCPZF83N2B
    /// How many of the newest leased closes `PM052` and `PM053` and `frob ticket doctor --evidence` count; the rules stay silent until that many exist. 50 is a few weeks of work.
    #[config(default = 50, enforcement)]
    pub share_window: u32,
    // frob:ticket 01MAMTBV3EHK0M7BXC04GN181M
    /// How many recent `fails-before` records one scheduled `frob test prove --audit` replays on a clean runner (is the named test still failing with the ticket's hunks reverted?); a replay that disagrees is `E-DOCTOR-REGRESSION-UNPROVEN` in `frob ticket doctor`. 0 turns the audit off.
    #[config(default = 5, enforcement)]
    pub audit_sample: u32,
}

/// Every pm table, loaded and validated from one `frob.toml`; the value later tickets consume.
#[derive(Debug, Clone, Default)]
pub struct PmConfig {
    /// `[pm]`.
    pub pm: PmTable,
    /// `[pm.wip]`.
    pub wip: PmWipTable,
    /// `[pm.classes]`.
    pub classes: PmClassesTable,
    /// `[pm.max_age_days]`.
    pub max_age_days: PmMaxAgeTable,
    /// `[pm.evidence]`.
    pub evidence: PmEvidenceTable,
}

impl PmConfig {
    /// Load `[pm]`, `[pm.wip]` and `[pm.classes]` from `<root>/frob.toml` (a missing file means defaults).
    ///
    /// # Errors
    ///
    /// The [`ConfigError`] for an unreadable file, bad TOML, an unknown key or requirement name (with a did-you-mean) or a mistyped value.
    pub fn load(root: &Path) -> Result<Self, ConfigError> {
        let cfg = Self::from_document(&gob_config::ConfigDocument::read(root, PRODUCT)?)?;
        tracing::debug!(root = %Shown::of(root), "pm config loaded");
        Ok(cfg)
    }

    /// Load `[pm]`, `[pm.wip]` and `[pm.classes]` from an already-parsed config document.
    ///
    /// # Errors
    ///
    /// The [`ConfigError`] for an unknown key or requirement name or a mistyped value.
    pub fn from_document(doc: &gob_config::ConfigDocument) -> Result<Self, ConfigError> {
        Ok(Self {
            pm: doc.table::<PmTable>()?.value,
            wip: doc.table::<PmWipTable>()?.value,
            classes: doc.table::<PmClassesTable>()?.value,
            max_age_days: doc.table::<PmMaxAgeTable>()?.value,
            evidence: doc.table::<PmEvidenceTable>()?.value,
        })
    }

    /// Like [`PmConfig::load`], but the repository-wide tables (`[pm]`, `[pm.wip]`, `[pm.classes]`) come from `<rev>:frob.toml` when that blob exists, so a branch cut before a limit changed enforces the current value; a missing blob or unreadable `rev` keeps the file in `root`.
    ///
    /// # Errors
    ///
    /// The [`ConfigError`] for an unreadable or invalid file in `root` or an invalid blob at `rev`.
    // frob:ticket 01M4GWKEMB266C6GTFEP4R3G7W
    pub fn load_repo_wide(root: &Path, rev: &str) -> Result<Self, ConfigError> {
        let local = Self::load(root)?;
        let Some(text) = blob_at(root, rev) else {
            return Ok(local);
        };
        let label = Path::new(rev);
        let cfg = Self {
            pm: gob_config::load_str::<PmTable>(&text, label)?.value,
            wip: gob_config::load_str::<PmWipTable>(&text, label)?.value,
            classes: gob_config::load_str::<PmClassesTable>(&text, label)?.value,
            max_age_days: gob_config::load_str::<PmMaxAgeTable>(&text, label)?.value,
            evidence: gob_config::load_str::<PmEvidenceTable>(&text, label)?.value,
        };
        tracing::debug!(rev, "pm config read from the base ref");
        Ok(cfg)
    }
}

/// The text of `frob.toml` at `rev` in the repository containing `root`, or `None` (logged) when the ref or blob is unavailable.
// frob:ticket 01M4GWKEMB266C6GTFEP4R3G7W
fn blob_at(root: &Path, rev: &str) -> Option<String> {
    let repo = gob_git::Repo::discover(root).ok()?;
    match repo.read_blob_at_capped(rev, "frob.toml", gob_fs::MAX_CONFIG_BYTES) {
        Ok(Some(bytes)) => String::from_utf8(bytes).ok(),
        Ok(None) => None,
        Err(e) => {
            tracing::debug!(rev, error = %e, "base-ref frob.toml unavailable; using the worktree copy");
            None
        }
    }
}
