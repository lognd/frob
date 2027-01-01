//! Rule metadata, findings, the global rule registry and exception data types.
//!
//! Declare a rule with `#[gob_rules::rule(..)]` (D107: every field required, `applies` checked
//! against the capability matrix, a colocated `.md` page); [`RuleDef`] is its static description.
//! The older `#[derive(gob_rules::Rule)]` is superseded by it; it registers itself via `inventory` and
//! appears in [`Registry::global`].
//!
//! ```
//! use gob_rules::{RuleId, Severity};
//! let id: RuleId = "COV006".parse().unwrap();
//! assert_eq!(id.family(), "COV");
//! assert!(Severity::Error > Severity::Unresolved);
//! ```

// Lets the `#[rule]` expansion name `::gob_rules` from inside this crate (~N88H9SY).
extern crate self as gob_rules;

mod baseline;
mod decl;
mod digest;
mod exception;
mod fix;
mod gate;
mod index;
pub mod indexgen;
mod meta;
mod precision;
mod precision_history;
mod product_registry;
mod reason;
mod redirects;
mod refactor;
mod registry;
pub mod rule_set;
pub mod rules;
mod settings;
pub mod tool_stage_ids;
pub mod unbounded;
mod vouch;
pub(crate) use gob_ir::vocab::{finding, id, nature, required, unresolved};

pub use baseline::{
    BASELINE_FILE, BASELINE_VERSION, Baseline, BaselineError, BaselineHost, BaselineRow, Growth,
    PruneInput, PruneReport, RATCHET_LOCK_FILE, RuleTable, TOOLS, TicketLife, baseline_file_name,
    dead_tables, growth, migrate_ratchet_lock, pruned_text, subject_of,
};
pub use decl::{
    Applies, Corpus, Emitted, EmittedEdit, EmittedFix, FileCx, FileRule, Measured, Out, RelayRule,
    RepoRule, RuleDecl, RuleDef, run_file, run_file_at, run_relay, run_repo,
};
pub use digest::{metas_digest, rules_digest};
pub use exception::{
    BoundException, Exception, ExceptionCtx, ExceptionKind, Resolved, apply_exceptions,
};
pub use finding::{Finding, Fingerprint, Fix, TextEdit};
pub use fix::{FixDrop, PluginEdit, PluginFix, cap_applicability};
pub use gate::{ALL_GATES, Gate, check_gate_override, gates_of, rule_in_gate};
pub use gob_caps as caps;
pub use gob_languages::Language;
pub use gob_macros::{Rule, rule};
pub use gob_text::FileInterner;
pub use id::{ParseRuleIdError, RuleId};
pub use index::{
    Body, BoundRule, FileFn, InapplicableFn, RelayFn, RepoFn, RuleIndex, SideInputFn, SubjectsFn,
    assert_unique,
};
pub use inventory;
pub use meta::{
    Applicability, FixKind, GAP_FAMILY, Needs, Polarity, Provenance, RuleEntry, RuleMeta, Scope,
    Severity, Tier,
};
pub use nature::{AGENT_INSTRUCTION, Audience, HEURISTIC_PREFIX, HeuristicNote, Nature};
pub use precision::{Demotion, MIN_DECIDED, PrecisionLedger, PrecisionRow, RuleTally};
pub use precision_history::{Dismissal, HISTORY_FILE, HistoryError, PrecisionHistory};
pub use product_registry::{
    PRODUCT_CRATES, ProductCrates, ProductRegistryError, check_registry, crate_of_module,
};
pub use reason::{BannedPattern, ReasonPolicy, ReasonRejected, check_reason};
pub use redirects::{RENAMED_IDS, RENAMED_SLUGS, RETIRED_IDS, RedirectError, Redirects};
pub use refactor::{HandMove, RefactorHost, move_command_words};
pub use registry::{Registry, RegistryError, RuleRow, RuleSettings};
pub use required::{PackFailure, RequiredReason};
pub use rule_set::{Hosted, RuleSet, bind_kind};
pub use settings::{drop_disabled_product_findings, shipped_in};
pub use unresolved::{RuleReport, UnknownClass, UnresolvedReason};
pub use vouch::{UNKNOWN_REASONS, Vouch, is_unknown_reason};

/// A declared rule; implemented by `#[derive(Rule)]`. Object safe.
pub trait Rule {
    /// The static metadata for this rule.
    fn meta(&self) -> &'static RuleMeta;
}
