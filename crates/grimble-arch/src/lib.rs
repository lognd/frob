//! The architecture rules CYCLE001, LARGE001, DEAD001, VIS001 and DUP001 over the symbol graph (design:
//! `rules.md` repo-scope family, ticket G10).
//!
//! [`analyze`] reads one [`gob_symbols::SymbolGraph`] and returns every verdict as an
//! [`Verdict`]; the product converts them to its own findings. The five rules never run one
//! by one: they are declared with `#[rule]` ([`rules`]) and staged, like the SYS rules.
//!
//! | Rule | Polarity | Fires | Unresolved |
//! |---|---|---|---|
//! | `CYCLE001` | Pc | a cycle of Must dependency edges (import, call, reference) between crates (files outside any crate) | a cycle that needs a May edge |
//! | `STAB001` | Pn | never (thresholds uncalibrated, so it never gates): at crate level, a crate that depends on a crate less stable than itself by more than `max(0.10, 1 / (Ca + Ce))` (Martin's instability `Ce / (Ca + Ce)` over the Cargo manifests) is a non-required Unresolved; at node level the same test runs over the code-path edges between nodes | never (a manifest edge is exact) |
//! | `HIST001` | Pn | never (history never gates): two nodes that changed together in git history (support 10, confidence 0.30, lift 2.0) with no flow, `depends on` or code path and no `never` claim between them are a non-required Unresolved | a shallow clone with too little history (non-required) |
//! | `HIST002` | Pn | never (history never gates): two nodes under a `never A depends on B` or `never A flows to B` claim that changed together anyway (lift 1.5) are a non-required Unresolved | as `HIST001` |
//! | `COH005` | Pn | never (reported, never gating): a unit with more than 5 distinct foreign members accessed, under one third of its accesses on its own type and at most 5 foreign modules is a non-required Unresolved (`feature-envy`) | accesses with an unresolved or external owner are excluded from the count and named in the message |
//! | `HIST003` | Pn | never (history never gates): a node whose changes co-change with 4 or more partners that each pass the `HIST001` measure test, declared or not, is a non-required Unresolved | as `HIST001` |
//! | `HIST004` | Pn | never (history never gates; off by default, on with a `[rules.HIST004]` severity): a node with at least 30 transactions whose share of `fix` subjects (scopes `ci`, `tests`, `lint`, `clippy`, `fmt` excluded) is at least 1.5 times the workspace median is a non-required Unresolved | as `HIST001`, and `history-no-convention` when under 20 percent of transactions have a Conventional Commits subject |
//! | `DUP007` | Pn | never (reported, never gating): a function whose body changed against the base while every structural clone of it at the base stayed as it was is a non-required Unresolved (`clone-changed-alone`); siblings changed in the same diff clear it | a function with no counterpart at the base, or a file unreadable at the base, is not judged |
//! | `LARGE001` | Pn | a function, method or type longer than `large_lines` | never (a size is exact) |
//! | `DEAD001` | P- | a private function or method no edge reaches | only May edges reach it, or an Unknown edge spells its name |
//! | `VIS001` | P- | a `pub` Rust free function outside the public API that no other package reaches | only a May edge reaches it from outside, or an Unknown edge from another package spells its name |
//! | `DUP001` | Pn | a block of 50 or more tokens copied 3 or more times (exact, renamed or same shape) | never (a token match is exact) |
//! | `DUP005` | Pn | a function whose statement shapes match another function's anywhere in the walk (off unless `dup_scan`) | never (a shape match is exact) |
//! | `DUP006` | Pn | a function outside a `dup_owners` crate whose statement shapes match a public function of that crate, at a 30-token floor (off unless `dup_owners` is set) | never (a shape match is exact) |
//! | `DUP004` | Pn | a function in a changed file whose statement shapes match another function's, in any order | never for a parsed function (a shape match is exact); required Unresolved when the repo has no function to examine |
//!
//! # Known limits
//!
//! - `CYCLE001` ignores Unknown edges (they name no target to close a cycle through) and every edge
//!   that leaves test or bench code (a `#[test]` or `#[cfg(test)]` unit, anything under `tests/` or
//!   `benches/`): Cargo allows a dev-dependency cycle, and the graph carries no manifest, so test and
//!   bench code is the stand-in for one.
//!   `DEAD001` still counts a call from test code as a use.
//! - `DEAD001` judges functions and methods only: the graph has no edge for a use in a type
//!   position, so a private type could look dead while it is not. A dynamic call that spells no
//!   name (`getattr(x, name)()`) is not matched to any unit.
//! - `VIS001` judges `pub` free functions in Rust files only (a type used in a type position has
//!   no edge), and the public API is the graph's `pub` chain plus `pub use` re-exports.
//! - `DUP001` compares 128-bit window hashes without verifying the tokens, so a collision could
//!   report a false clone (astronomically unlikely); it lexes Rust, Python, TypeScript and C#
//!   files outside tests, ignores comments and imports, and its thresholds are constants.
//! - The pass reads one graph. `DUP001` window hashes are cached in a content-addressed index under
//!   the git common dir, shared by all worktrees; a damaged index fails closed as `DUP003`.
//! - The index is content addressed and checksummed, not authenticated: a checksum catches damage, not a
//!   writer. Anyone who can write under the git common dir can also read any key kept there, so a MAC
//!   would add no protection; a planted entry that carries a valid checksum can hide or forge a clone.
//!   The common dir is trusted like `.git/hooks`; delete `<common>/frob/dup-index` to discard it.

// frob:ticket 01M3Z7141TW2H3HXJRK1QBHP7T

mod clone_alone;
mod clone_alone_facts;
mod cochange;
mod cycle;
mod dead;
mod dup;
mod dup_index;
mod dup_lex;
mod dup_struct;
mod envy;
pub mod host;
mod large;
pub mod rules;
mod stab;
mod vis;

use std::collections::{BTreeMap, BTreeSet};

use gob_symbols::SymbolGraph;

pub use clone_alone::{CloneAloneFacts, CloneUnit, analyze_clone_alone};
pub use clone_alone_facts::clone_alone_facts;
pub use cochange::{
    ClaimPair, CochangeFacts, HistTx, History, analyze_history, history_unavailable,
};
pub use envy::{EnvyFacts, EnvyUnit, ForeignAccess, analyze_envy};
pub use stab::{CrateEdges, NodeStabFacts, analyze_nodes, manifest_edges};

pub use grimble_verdict::Verdict;

/// Rule id of the import cycle rule.
pub const CYCLE: &str = "CYCLE001";
/// Rule id of the oversized unit rule.
pub const LARGE: &str = "LARGE001";
/// Rule id of the dead unit rule.
pub const DEAD: &str = "DEAD001";

/// Rule id of the unstable dependency rule (a crate depends on a less stable crate).
pub const STAB: &str = "STAB001";

// frob:ticket 01MB9EG957TNBAY8D3XHPVQ1VB
/// Rule id of the hidden co-change rule (nodes that change together with no declared relation).
pub const HIST_HIDDEN: &str = "HIST001";

// frob:ticket 01MB9EG957TNBAY8D3XHPVQ1VB
/// Rule id of the co-change against a claim rule.
pub const HIST_CLAIM: &str = "HIST002";

// frob:ticket 01MB9EGAQZAWRN1Q6XMPRQCD2E
/// Rule id of the shotgun surgery rule (a node that changes together with four or more partners).
pub const HIST_SHOTGUN: &str = "HIST003";

// frob:ticket 01MB9EGDJXPY5WDX75EJ1QPVQP
/// Rule id of the bug-fix density rule (a node whose fix share is far above the workspace median; off by default).
pub const HIST_BUG: &str = "HIST004";

// frob:ticket 01MB9EGCWG5BJZZ8EYPWNPR9BV
/// Rule id of the feature envy rule (a unit that uses other types' members more than its own).
pub const COH_ENVY: &str = "COH005";

/// Rule id of the visibility wider than its uses rule.
pub const VIS: &str = "VIS001";

/// Rule id of the exact duplicated code rule (rung R1).
pub const DUP: &str = "DUP001";

/// Rule id of the renamed or same-shape duplicated code rule (rungs R2 and R3).
pub const DUP_RENAMED: &str = "DUP002";

/// Rule id of the unusable clone index rule.
pub const DUP_INDEX: &str = "DUP003";

/// Rule id of the structural (statement-shape) clone rule, scoped to changed files.
pub const DUP_STRUCT: &str = "DUP004";

/// Rule id of the whole-repo structural clone scan (the nightly form of `DUP004`).
pub const DUP_SCAN: &str = "DUP005";

/// Rule id of the owner-clone rule: a function outside an owner crate that copies an owner's public function.
pub const DUP_OWNER: &str = "DUP006";

// frob:ticket 01MB9EG9Y85T2W0C58F1GXEHBK
/// Rule id of the clone changed alone rule (a function edited while its structural clone was not).
pub const DUP_ALONE: &str = "DUP007";

/// Default token floor of a `DUP006` function (the `dup_min_fn_tokens` knob); far below the window size because owner functions are short.
pub const DUP_OWNER_MIN_TOKENS: u64 = 30;

/// Default tokens a window needs to count as a clone; shorter repeats are idiom, not copy and paste.
pub const DUP_MIN_TOKENS: u64 = 50;

/// Default disjoint sites a block needs before it is reported; two copies are tolerated (the threshold is contested).
pub const DUP_MIN_OCCURRENCES: u64 = 3;

/// Everything the architecture pass reads.
pub struct ArchInput<'a> {
    /// The symbol graph of the walk.
    pub graph: &'a SymbolGraph,
    /// Repo-relative file path to the crate (package) that owns it; a file absent here is its own node.
    pub crates: &'a BTreeMap<String, String>,
    /// Crate directory to the crate directories it depends on in its Cargo manifest ([`manifest_edges`]); `STAB001` reads it.
    // frob:ticket 01MB9EG7NZ769G7WM67N43JYD5
    pub crate_edges: &'a CrateEdges,
    /// A unit longer than this many lines fires `LARGE001`; 0 turns the rule off.
    pub large_lines: usize,
    /// Tokens a window needs to count as a `DUP001` clone; 0 turns the rule off ([`DUP_MIN_TOKENS`] by default).
    pub dup_min_tokens: usize,
    /// Disjoint copies a block needs for `DUP001` to fire; below 2 turns the rule off ([`DUP_MIN_OCCURRENCES`] by default).
    pub dup_min_occurrences: usize,
    /// The text of a repo-relative file, `None` when unreadable (only called when `LARGE001` or `DUP001` is on).
    pub read: &'a dyn Fn(&str) -> Option<String>,
    /// Directory of the shared `DUP001` clone index ([`dup_index_dir`]); `None` computes every run without one.
    pub dup_index: Option<&'a std::path::Path>,
    /// Repo-relative files changed against the base; `DUP004` runs only for these (empty turns it off).
    pub changed: &'a BTreeSet<String>,
    /// Run the whole-repo structural clone scan (`DUP005`); off, the rule is not applicable.
    pub dup_scan: bool,
    /// Crates whose public functions `DUP006` protects from copies; empty turns the rule off (not applicable).
    pub dup_owners: &'a [String],
    /// Tokens a function needs before `DUP006` compares it, so tiny getters do not flood findings ([`DUP_OWNER_MIN_TOKENS`] by default); 0 turns `DUP006` off.
    // frob:ticket 01M9XZ9KFZN6DHA4H7VSCJZ26M
    pub dup_min_fn_tokens: usize,
    /// True for a method name the active engine pack calls itself (`Update`); `DEAD001` treats such C# methods as live roots.
    pub is_engine_entry: &'a dyn Fn(&str) -> bool,
}

/// The shared clone index directory for the checkout at `root` (under the git common dir), `None` outside git.
pub fn dup_index_dir(root: &std::path::Path) -> Option<std::path::PathBuf> {
    dup_index::dir_for(root)
}

/// What the architecture pass found and examined.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ArchReport {
    /// Findings of the five rules, sorted by file, rule and anchor.
    pub findings: Vec<Verdict>,
    /// Subjects examined per rule (nodes, sized units, private functions, `pub` functions, lexed files); a rule that is off has none.
    pub subjects: BTreeMap<&'static str, usize>,
    /// Rules whose whole scope is absent here (rule id to the reason), so zero subjects is not a gap.
    pub not_applicable: BTreeMap<&'static str, String>,
}

/// Run `VIS001`, recording its subject count and, when there is nothing to judge, why it does not apply.
fn check_vis(input: &ArchInput<'_>, report: &mut ArchReport) -> Vec<Verdict> {
    let (findings, candidates) = vis::check(input.graph, input.crates);
    report.subjects.insert(VIS, candidates);
    if !vis::has_rust(input.graph) {
        tracing::debug!("no Rust units in the walk; VIS001 does not apply");
        report
            .not_applicable
            .insert(VIS, "no Rust source files in the walk".to_owned());
    } else if candidates == 0 {
        tracing::debug!("no pub Rust free function outside the public API; VIS001 does not apply");
        report.not_applicable.insert(
            VIS,
            "no pub Rust free function outside the public API to judge".to_owned(),
        );
    }
    findings
}

/// Run `STAB001` over the manifest edges, recording its subjects or why it does not apply.
// frob:ticket 01MB9EG7NZ769G7WM67N43JYD5
fn check_stab(input: &ArchInput<'_>, report: &mut ArchReport) {
    let (findings, edges) = stab::check(input.crate_edges);
    report.subjects.insert(STAB, edges);
    if edges == 0 {
        tracing::debug!("no Cargo dependency joins two crates; STAB001 does not apply");
        report.not_applicable.insert(
            STAB,
            "no Cargo dependency joins two crates in the walk".to_owned(),
        );
    }
    report.findings.extend(findings);
}

/// Run `DUP004` over the changed files and `DUP005` over the whole repo, each when its scope is on.
fn check_dup_struct(input: &ArchInput<'_>, report: &mut ArchReport) {
    if input.changed.is_empty() {
        tracing::debug!("no changed files against a base; DUP004 does not apply");
        report.not_applicable.insert(
            DUP_STRUCT,
            "no changed files to scope the structural clone check to".to_owned(),
        );
    } else {
        let (findings, lexed) = dup_struct::check(
            input.graph,
            input.read,
            input.dup_min_tokens,
            input.dup_min_occurrences,
            input.changed,
        );
        report.subjects.insert(DUP_STRUCT, lexed);
        report.findings.extend(findings);
    }
    if input.dup_scan {
        let (findings, lexed) = dup_struct::scan(
            input.graph,
            input.read,
            input.dup_min_tokens,
            input.dup_min_occurrences,
        );
        report.subjects.insert(DUP_SCAN, lexed);
        report.findings.extend(findings);
    } else {
        tracing::debug!("whole-repo scan off; DUP005 does not apply");
        report.not_applicable.insert(
            DUP_SCAN,
            "the whole-repo structural clone scan is off (set `[grimble] dup_scan = true`)"
                .to_owned(),
        );
    }
}

/// Run `DUP006` when `dup_owners` names a crate, recording its subjects or why it does not apply.
fn check_dup_owner(input: &ArchInput<'_>, report: &mut ArchReport) {
    if input.dup_owners.is_empty() {
        tracing::debug!("dup_owners is empty; DUP006 does not apply");
        report.not_applicable.insert(
            DUP_OWNER,
            "no owner crate is listed (set `[grimble] dup_owners`)".to_owned(),
        );
        return;
    }
    let (findings, lexed) = dup_struct::owner_check(
        input.graph,
        input.read,
        input.crates,
        input.dup_owners,
        input.dup_min_fn_tokens,
    );
    report.subjects.insert(DUP_OWNER, lexed);
    report.findings.extend(findings);
}

/// Run `CYCLE001`, `LARGE001`, `DEAD001`, `VIS001` and `DUP001` over `input`.
pub fn analyze(input: &ArchInput<'_>) -> ArchReport {
    let mut report = ArchReport::default();
    let (findings, nodes) = cycle::check(input.graph, input.crates);
    report.subjects.insert(CYCLE, nodes);
    report.findings.extend(findings);
    if nodes == 0
        && input
            .graph
            .files()
            .all(|(_, info)| info.language.is_empty() || info.language == "grmb")
    {
        tracing::debug!("no source units in the walk; architecture rules do not apply");
        for id in [
            CYCLE,
            LARGE,
            DEAD,
            VIS,
            DUP,
            DUP_RENAMED,
            DUP_INDEX,
            DUP_STRUCT,
            DUP_SCAN,
            DUP_OWNER,
        ] {
            report
                .not_applicable
                .insert(id, "no source files in the walk".to_owned());
        }
    } else if nodes == 0 {
        tracing::debug!("no edge joins two nodes; CYCLE001 does not apply");
        report.not_applicable.insert(
            CYCLE,
            "no import edge joins two crates or files in the walk".to_owned(),
        );
    }
    if input.large_lines > 0 {
        let (findings, sized) = large::check(input.graph, input.large_lines, input.read);
        report.subjects.insert(LARGE, sized);
        if sized == 0 {
            report
                .not_applicable
                .insert(LARGE, "no function, method or type to size".to_owned());
        }
        report.findings.extend(findings);
    } else {
        tracing::debug!("LARGE001 is off (large_lines = 0)");
    }
    check_stab(input, &mut report);
    let (findings, candidates) = dead::check(input.graph, input.is_engine_entry);
    report.subjects.insert(DEAD, candidates);
    if candidates == 0 {
        report
            .not_applicable
            .insert(DEAD, "no private function or method to judge".to_owned());
    }
    report.findings.extend(findings);
    let findings = check_vis(input, &mut report);
    report.findings.extend(findings);
    let (findings, lexed) = dup::check(
        input.graph,
        input.read,
        input.dup_min_tokens,
        input.dup_min_occurrences,
        input.dup_index,
    );
    report.subjects.insert(DUP, lexed);
    report.subjects.insert(DUP_RENAMED, lexed);
    report.subjects.insert(DUP_INDEX, lexed);
    if lexed == 0 {
        for id in [DUP, DUP_RENAMED, DUP_INDEX] {
            report
                .not_applicable
                .insert(id, "no source file to lex for clones".to_owned());
        }
    }
    report.findings.extend(findings);
    check_dup_struct(input, &mut report);
    check_dup_owner(input, &mut report);
    report
        .findings
        .sort_by(|a, b| (&a.file, a.rule, &a.anchor).cmp(&(&b.file, b.rule, &b.anchor)));
    tracing::info!(
        findings = report.findings.len(),
        subjects = ?report.subjects,
        "architecture pass done"
    );
    report
}
