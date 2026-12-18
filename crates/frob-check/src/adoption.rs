//! The `ADOPT` rule registrations; the detectors, `Facts` and `Gap` live in `gob_check::adoption` so grimble and crunk reach them.
//!
//! These four markers keep the rule ids, pages and metadata in the frob rule catalog only
//! (`docs/design/shared/adoption.md`, slice AD1); the detection itself is product-neutral.

// frob:ticket 01MA2PVP30P9554QMYEJ5AB8C0

use std::path::Path;

pub use gob_check::adoption::{
    Facts, GAP_CLASS, Gap, MIN_CODE_FILES, MIN_DESIGN_FILES, Topic, detect_from,
};

/// The gaps of the repository at `root`, with the rules `frob.toml` switched off removed.
#[must_use]
pub fn detect(root: &Path) -> Vec<Gap> {
    gob_check::adoption::detect(root, &["frob.toml"])
}

/// No `.grmb` model and no `grimble.toml`, though the repository holds code.
///
/// A gap, not a finding: the owner may use only frob, so a missing model never fails a build.
/// The detector counts files of a supported language and looks for a model by name.
#[derive(Debug, Clone, Copy, Default, gob_rules::Rule)]
#[rule(
    id = "ADOPT001",
    slug = "no-model",
    family = "ADOPT",
    severity = Unresolved,
    tier = Universal,
    scope = Repo,
    fix = Manual,
    version = 1
)]
pub struct Adopt001;

/// A lockfile exists but no dependency vetting was requested or recorded.
///
/// A gap, not a finding. It speaks when a `Cargo.lock` is present and none of `grimble-vet.toml`,
/// `.grimble/vet.toml`, `.grimble/vet-meta.toml` or `.grimble/advisory-db` exists.
#[derive(Debug, Clone, Copy, Default, gob_rules::Rule)]
#[rule(
    id = "ADOPT003",
    slug = "no-dependency-vetting",
    family = "ADOPT",
    severity = Unresolved,
    tier = Universal,
    scope = Repo,
    fix = Manual,
    version = 1
)]
pub struct Adopt003;

/// A CI workflow exists but no step runs `frob check`.
///
/// A gap, not a finding. It speaks when `.github/workflows` holds workflow files and none of
/// them contains the text `frob check`; the command offered is the step to add.
#[derive(Debug, Clone, Copy, Default, gob_rules::Rule)]
#[rule(
    id = "ADOPT004",
    slug = "ci-without-check",
    family = "ADOPT",
    severity = Unresolved,
    tier = Universal,
    scope = Repo,
    fix = Manual,
    version = 1
)]
pub struct Adopt004;

/// UI design files exist but there is no `crunk.toml`.
///
/// A gap, not a finding. It speaks when at least three `.css` or `.tsx` files exist and the
/// repository root has no `crunk.toml`.
#[derive(Debug, Clone, Copy, Default, gob_rules::Rule)]
#[rule(
    id = "ADOPT007",
    slug = "no-design-checks",
    family = "ADOPT",
    severity = Unresolved,
    tier = Universal,
    scope = Repo,
    fix = Manual,
    version = 1
)]
pub struct Adopt007;
