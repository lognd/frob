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

/// The repository is not ready for frob yet: no git repository, no commit identity, no commit or no `frob.toml`.
///
/// A gap, not a finding, and offered only by `frob next` (`frob check` refuses with `E-NO-CONFIG`
/// before any gap could be reported). It names one missing piece at a time, in the order the later
/// ones need the earlier: `git init`, `git config user.name`, `git config user.email`, a first
/// commit, then `frob init`. Each command moves the answer on, so following `next` never loops.
// frob:ticket 01MA5YTQ47BC5V3CD5YS4Z64F9
#[derive(Debug, Clone, Copy, Default, gob_rules::Rule)]
#[rule(
    id = "ADOPT000",
    slug = "not-set-up",
    family = "ADOPT",
    severity = Unresolved,
    tier = Universal,
    scope = Repo,
    fix = Manual,
    version = 1
)]
pub struct Adopt000;

/// No `.grmb` model and no `grimble.toml`, though the repository holds code.
///
/// A gap, not a finding: the owner may use only frob, so a missing model never fails a build.
/// It speaks when the root holds a project manifest (`Cargo.toml`, `package.json`, `go.mod`,
/// `pyproject.toml`) or at least five files of a supported language, and no model exists by name.
/// The command offered is `frob init --with grimble`.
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
/// `.grimble/vet.toml`, `.grimble/vet-meta.toml`, `.grimble/advisory-db` or `.grimble/vet-ran`
/// (the marker `grimble vet` leaves once it ran) exists. The command offered is `grimble vet`.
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
/// them contains the text `frob check`; the command offered, `frob next --ci`, prints the step to add.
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

/// An AI coding harness works in the repository but frob's agent wiring is absent.
///
/// A gap, not a finding. It speaks when `.claude/`, `AGENTS.md`, `CLAUDE.md` or `.cursor/` exists
/// and neither the `frob:agent-begin` block in `AGENTS.md` or `CLAUDE.md` nor a `frob` MCP server in
/// `.claude/settings.json` is present. The user-level hooks `frob agent install` writes live
/// outside the repository, so they are never read and never silence the gap; `frob init --agent`
/// writes the project files that do. The command offered is `frob init --agent`.
#[derive(Debug, Clone, Copy, Default, gob_rules::Rule)]
#[rule(
    id = "ADOPT006",
    slug = "agent-without-frob",
    family = "ADOPT",
    severity = Unresolved,
    tier = Universal,
    scope = Repo,
    fix = Manual,
    version = 1
)]
pub struct Adopt006;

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

/// Markdown names many code symbols, code exists, and no `frob:doc` link ties a doc to code.
///
/// A gap, not a finding. It speaks when the markdown files (the first 200, 256 KiB each) name at
/// least ten distinct code-like symbols in inline code (`a::b`, `f()`, `snake_case`, `CamelCase`;
/// fenced blocks are skipped), at least one code file exists, and no markdown or code file contains
/// a `frob:doc` directive. A docs-only repository never speaks. The command offered is `frob stale`,
/// which lists drifted links and prints the `frob ack` command; `frob tutorial drift` teaches the
/// `// frob:doc path#heading` comment that creates a link.
#[derive(Debug, Clone, Copy, Default, gob_rules::Rule)]
#[rule(
    id = "ADOPT009",
    slug = "docs-without-links",
    family = "ADOPT",
    severity = Unresolved,
    tier = Universal,
    scope = Repo,
    fix = Manual,
    version = 1
)]
pub struct Adopt009;

/// Version tags exist but `frob.toml` declares no `[release]` table.
///
/// A gap, not a finding. It speaks when the repository's refs hold at least one tag that looks like
/// a version (`v1.2.0`, `frob-v0.5`: an optional prefix, then `N.N`) and `frob.toml` has no
/// `[release]` table. Tags are read from `.git/refs/tags` and `.git/packed-refs`, so a linked
/// worktree reads as no tags. The command offered is `frob release status`, which says what a
/// release needs; `frob tutorial release` teaches the scope.
// frob:ticket 01MB75HPDAJYRGMSYN0V5Q24X3
#[derive(Debug, Clone, Copy, Default, gob_rules::Rule)]
#[rule(
    id = "ADOPT010",
    slug = "releases-without-scope",
    family = "ADOPT",
    severity = Unresolved,
    tier = Universal,
    scope = Repo,
    fix = Manual,
    version = 1
)]
pub struct Adopt010;
