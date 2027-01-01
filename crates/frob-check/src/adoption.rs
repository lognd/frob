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

/// Save how many live Error findings a whole `frob check` left and which rule has the most, for `ADOPT008`.
///
/// Called only for an unscoped run (no `--ticket`, `--only` or `--base`), so the count is the whole repository's.
// frob:ticket 01MB8VE73VJFRH6WVGGMVSF1RF
pub fn record_check(root: &Path, findings: &[gob_rules::Finding]) {
    let errors = findings
        .iter()
        .filter(|f| f.severity == gob_rules::Severity::Error)
        .map(|f| f.rule.as_str());
    gob_check::adoption_probe::CheckTally::of(errors).save(root);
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

/// Tests and a model exist, but nothing binds evidence to a test.
///
/// A gap, not a finding. It speaks when at least three test files exist (by name: under `tests/` or
/// `test/`, or named `*_test.*`, `test_*`, `*.test.*`, `*.spec.*`), at least one `.grmb` model
/// exists, and neither a `verified_by` clause in a model nor an `[[evidence.runner]]` table in
/// `frob.toml` or `grimble.toml` does. The command offered is `grimble status --view vmodel`, which
/// lists each node's state and what would bind it; `grimble tutorial vmodel` teaches `verified_by`.
// frob:ticket 01MB8VE73VJFRH6WVGGMVSF1RF
#[derive(Debug, Clone, Copy, Default, gob_rules::Rule)]
#[rule(
    id = "ADOPT002",
    slug = "tests-unbound",
    family = "ADOPT",
    severity = Unresolved,
    tier = Universal,
    scope = Repo,
    fix = Manual,
    version = 1
)]
pub struct Adopt002;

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

/// The history shows a team or an agent at work, and there is no tickets branch.
///
/// A gap, not a finding. It speaks when the last hundred first-parent commits have more than one
/// author email or an agent's `Co-Authored-By` trailer (Claude, Copilot, Codex, Gemini, Cursor,
/// Aider, Devin), and no `frob-tickets` branch (or the `[tickets] branch` the config names) exists
/// locally or on a remote. A repository whose `[tickets] ref_mode` is not `orphan` never speaks.
/// The command offered is `frob ticket branch init`; `frob tutorial tickets` teaches the ledger.
// frob:ticket 01MB8VE73VJFRH6WVGGMVSF1RF
#[derive(Debug, Clone, Copy, Default, gob_rules::Rule)]
#[rule(
    id = "ADOPT005",
    slug = "history-without-tickets",
    family = "ADOPT",
    severity = Unresolved,
    tier = Universal,
    scope = Repo,
    fix = Manual,
    version = 1
)]
pub struct Adopt005;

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

/// The last `frob check` left Error findings standing and there is no baseline file.
///
/// A gap, not a finding, and it never runs a check: `frob check` saves the count of its live Error
/// findings and the rule with the most of them in `.frob/last-check.json` (local, git-ignored), and
/// the gap reads that. It speaks when the count is above zero and `frob-baseline.toml` does not
/// exist. The command offered is `frob baseline adopt RULE --reason R --ticket T` for the rule with
/// the most standing Errors; `frob tutorial ratchet` teaches paying the debt down.
// frob:ticket 01MB8VE73VJFRH6WVGGMVSF1RF
#[derive(Debug, Clone, Copy, Default, gob_rules::Rule)]
#[rule(
    id = "ADOPT008",
    slug = "errors-without-baseline",
    family = "ADOPT",
    severity = Unresolved,
    tier = Universal,
    scope = Repo,
    fix = Manual,
    version = 1
)]
pub struct Adopt008;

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
