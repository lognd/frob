//! The `frob` product: its config tables and verbs on the shared CLI root.
//!
//! [`cli`] assembles the root (`check` and `doctor` are the generic `gob-product` verbs over
//! [`FrobProduct`]); `main` only runs it. Verbs live in their own
//! modules: [`doctor`], [`init`], [`config_cmd`] (`config show`, `config
//! sync`), [`ticket`] (`ticket ...` and the hidden `merge-driver`) and the
//! built-in `schema` from `gob-cli`; the lease, worktree, evidence, tests and
//! ack, check and land verbs come from their sibling crates' `register`; [`milestone_cmd`] holds `milestone new/add/show/list`; [`cycle_cmd`] holds `cycle new/show/list/close`; [`release_cmd`] holds `release changelog`; [`doc_cmd`] holds `doc remap`; [`agent_cmd`] holds `agent sync/status/install/uninstall/brief` over the emitters in [`agent`]. Config knobs are the
//! `ConfigTable` structs in [`config`].

pub mod agent;
pub mod agent_cmd;
pub mod agent_digest_cmd;
pub mod agent_heavy_cmd;
pub mod agent_hook_cmd;
pub mod agent_install_cmd;
pub mod agent_profile_cmd;
pub mod approve_cmd;
pub mod baseline_cmd;
pub mod board_cmd;
mod check_view;
pub mod config;
mod config_adoption;
pub mod config_cmd;
pub mod coord_cmd;
pub mod cycle_cmd;
pub mod dismiss_cmd;
pub mod doc_cmd;
pub mod doctor;
pub(crate) mod doctor_js;
pub mod doctor_sorries;
pub(crate) mod doctor_tools;
pub mod explain_cmd;
pub mod find_cmd;
pub mod first_run;
pub mod fmt_cmd;
mod forecast_view;
pub mod groups;
pub mod status_cmd;
pub mod tutorial_cmd;
pub(crate) use frob_ledger::freshness;
pub mod claim_notices_cmd;
pub mod init;
pub mod lease_cmd;
pub mod migrate_cmd;
pub mod milestone_cmd;
pub mod milestone_evidence_cmd;
pub mod mirror_cmd;
pub mod mirror_recreate_cmd;
pub mod next_cmd;
mod next_steps;
pub mod owners;
pub(crate) mod pathtext;
pub mod plan_cmd;
mod pretty;
mod product;
pub mod profile;
pub mod profile_cmd;
mod refactor_accept_rekey;
mod refactor_carry;
pub mod refactor_cmd;
mod refactor_cochange;
mod refactor_errors;
mod refactor_hotspots;
mod refactor_lease;
mod refactor_move;
mod refactor_move_symbol;
mod refactor_pins;
mod refactor_prose;
mod refactor_rekey;
mod refactor_rename;
mod refactor_source;
mod refactor_stage;
mod refactor_symbol_lock;
mod refactor_target;
mod refactor_tests;
mod refactor_text;
pub mod refresh_cmd;
pub mod release_cmd;
pub mod rule_cmd;
mod stale;
pub mod stats_cmd;
mod sync_hook;
pub mod teach_cmd;
mod text_view;
pub mod ticket;
pub mod tour_cmd;
pub mod train_tests;
pub mod trust_cmd;
pub mod update;
mod workspace;

use gob_cli::Cli;

pub use product::FrobProduct;

/// Product name, also the config file stem (`frob.toml`).
pub const PRODUCT: &str = "frob";

/// The fully registered `frob` command-line root: the generic `check` and `doctor`, then frob's verbs.
pub fn cli() -> Cli {
    gob_product::cli::<FrobProduct>()
}
