//! The product-neutral check pipeline that frob and grimble both drive
//! (design: `docs/design/shared/rules.md section 2 and 4`, `cli.md`
//! section 2, decisions D27, D30, D61 and D62).
//!
//! A product implements [`Product`] and calls [`run`]. It never has to
//! re-implement the walk, the caches, tool stages, fixes, telemetry or the
//! report; it supplies its inputs, its rules and its scope semantics.
//!
//! # Pipeline
//!
//! [`run`] does, in order: walk (`[check] exclude`, `size_cap`); the product's
//! [`Product::collect`]; per-file rules in parallel against the findings cache;
//! repo rules against the repo-rule cache; the product's scoped rules when a
//! scope is requested; `must_measure` accounting; the `[[check.tool]]` stages;
//! the product's exceptions over the union; a final sort by file, line and
//! rule. The tool stages run through `gob-exec`, each timed and reported
//! outside the `[perf]` budget.
//!
//! # Cache keys
//!
//! | Layer | Key |
//! |---|---|
//! | per-file rule | file digest, rule id, rule version, side-input digest (path folded in) |
//! | repo rule | inputs digest (all file digests plus [`Product::repo_digest`]) with the rule version folded in, rule id |
//!
//! # Subject accounting
//!
//! Every pass reports how many subjects each rule examined
//! ([`CheckReport::subjects_examined`]): a per-file rule counts one subject per
//! file its check [examines](FileCheck::examines), a repo group counts through
//! [`RepoGroup::counting`], scoped rules through [`ScopedFindings::subjects`].
//! A rule flagged `must_measure` in its `#[derive(Rule)]` that examined zero
//! subjects, and whose scope is [applicable](Product::applicable), becomes one
//! Unresolved finding carrying [`gob_rules::RequiredReason::ZeroSubjects`], so
//! the gate fails (docs/design/shared/cli-contract.md section 2). A scoped run skips this for per-file
//! rules: the scope may simply hold no file the rule applies to.
//!
//! # Fixes
//!
//! `--fix` writes every finding's Deterministic [`gob_rules::Fix`] (atomic
//! per fix; overlapping, out-of-range and unparsable fixes skipped; a file
//! changed since the check refused with `E-FIX-STALE` (`CheckError::FixStale`); files written by
//! temp-and-rename and restored when a later write fails), then runs the pipeline once more and
//! reports applied and remaining findings.
//!
//! # Boundaries
//!
//! This crate depends on no frob crate (a test enforces it with `cargo
//! metadata`), so grimble links it without pulling frob in.

pub mod adoption;
pub mod adoption_probe;
pub mod adoption_state;
pub mod applicability;
pub mod base_unknowns;
pub mod baseline_input;
pub mod build_id;
mod cargo_json;
mod config;
mod core;
mod defs;
mod error;
mod filecheck;
mod fix;
pub mod fix_validate;
mod fmt_fix;
mod fmt_parse;
pub mod gate001;
// frob:ticket 01M4CXSZ5PYK101KSEH6SJ9WYR
pub mod incompleteness;
// frob:ticket 01M5HGCQ5CDB7HEEFGTRVP9DA6
pub mod incompleteness_live;
mod options;
mod packages;
mod pipeline;
mod precision_history;
mod prereq;
pub mod proc002;
mod product;
mod product_rules;
mod repo;
mod report;
mod required;
mod rule_set;
mod rules;
// frob:ticket 01M4D94PD6M68GJ6MEDBVDP7MK
mod sarif;
mod semver_parse;
pub mod sibling;
pub mod sibling_doc;
mod status;
mod store;
mod telemetry;
mod tool_def;
mod tool_key;
mod tool_parse;
mod tools;
pub mod trust_from;
mod type_parse;
mod version_bump;

pub use config::{CheckTable, FailOn, PerfTable, ToolParser, ToolStage, ToolTier, TypesTable};
pub use core::{Core, FileIndex};
pub use error::CheckError;
pub use filecheck::{CheckCtx, FileCheck, SharedCtx};
pub use gob_cache::ArtifactKey;
#[doc(hidden)]
pub use gob_rules as __rules;
pub use options::{RunOptions, TrustFromSpec};
pub use packages::{public_surface_differs, touched_packages};
pub use pipeline::{engine_fingerprint, run};
pub use precision_history::dismiss;
pub use product::{
    BranchChanges, CollectCx, Collected, CountFn, External, NoScope, Product, RepoGroup, RunFn,
    ScopeView, ScopedFindings, Snapshot,
};
pub use report::{
    AppliedFix, CheckReport, Counts, FixOutcome, SkippedFix, StageTime, Stats, Timing,
};
pub use rule_set::RuleSet;
pub use rules::{Perf001, Proc001, Proc002, Read001, Tool001, Tool002};
pub use status::{
    FidelityReport, HoleSite, LanguageFidelity, OtherCopy, SiblingRow, SkippedReport,
    SubjectStatus, hole_caveat, is_binary, locate_hole, malformed_project_finding, opaque_finding,
    subject_status, subject_status_for, unreadable_finding, unresolved_finding,
    unresolved_finding_at,
};
pub use tool_def::ToolDef;
pub use tools::{ToolMemo, ToolTrust, vet_stage};
pub use type_parse::{is_strict_checker, type_facts_from_output};
