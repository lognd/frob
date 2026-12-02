//! UX001 to UX007: the design-cycle pack's rules, wired into `crunk check`. Opt-in
//! through `[packs] design_cycle = true` (docs/design/crunk/crunk.md section 8); the judgement is
//! [`crunk_rules::ux`], so this module only gathers the project's facts and turns the findings
//! into rule findings.
//!
//! - UX001 `route-has-screen`: a `design/ia/sitemap.toml` route no screen serves.
//! - UX002 `flow-dead-end`: a `design/flows/*.flow.toml` state with no way out. A state whose
//!   name (the part after `:`) is `done`, `end`, `exit`, `complete`, `completed` or `success`
//!   ends the flow on purpose and is not a dead end.
//! - UX003 `flow-unreachable`: a flow state no path from the flow's first state reaches.
//! - UX004 `flow-motion`: an edge to an undeclared state, or a motion that is a literal, not a
//!   duration token, over the bound or without a reduced-motion twin; Unresolved when no duration
//!   tokens exist to judge against.
//! - UX005 `qa-evidence`: a failed walkthrough step, a major heuristic finding without an owner,
//!   a finding without evidence, a screen without heuristic coverage; a malformed QA file is
//!   Unresolved. Silent for a project with no QA files.
//! - UX006 `flow-no-error-path`: a state listed in the flow file's `fallible` array with no edge
//!   into a state named `error*` or `fail*`.
//! - UX007 `flow-missing-branch`: a `[decisions]` state with no outgoing edge for one of its
//!   listed trigger branches.

// frob:ticket 01M4CXSFVWX6H3PNV29ZTQ7YT9

use std::collections::{BTreeMap, BTreeSet};

use crunk_rules::ux::flows::{FlowIssue, FlowNotes, check_flow_rules};
use crunk_rules::ux::ia::{IaFacts, IaFinding, IaIssue, ScreenRoute, check_ia};
use crunk_rules::ux::motion::{MotionIssue, check_motion_rules};
use crunk_rules::ux::qa::{QaIssue, check_qa_rules};
use gob_check::{RepoGroup, Snapshot};
use gob_rules::{Finding, Rule, RuleId, Severity, UnresolvedReason};
use gob_text::{FileInterner, Span, TextRange, TextSize};

use crate::Crunk;

/// A sitemap route has no screen.
#[derive(Debug, Clone, Copy, Default, Rule)]
#[rule(
    id = "UX001",
    slug = "route-has-screen",
    family = "UX",
    product = "crunk",
    severity = Error,
    tier = Universal,
    scope = Repo,
    fix = Manual,
    version = 1
)]
pub struct Ux001;

/// A flow state has no way out.
#[derive(Debug, Clone, Copy, Default, Rule)]
#[rule(
    id = "UX002",
    slug = "flow-dead-end",
    family = "UX",
    product = "crunk",
    severity = Error,
    tier = Universal,
    scope = Repo,
    fix = Manual,
    version = 1
)]
pub struct Ux002;

/// A flow state cannot be reached from the flow's first state.
#[derive(Debug, Clone, Copy, Default, Rule)]
#[rule(
    id = "UX003",
    slug = "flow-unreachable",
    family = "UX",
    product = "crunk",
    severity = Error,
    tier = Universal,
    scope = Repo,
    fix = Manual,
    version = 1
)]
pub struct Ux003;

/// A flow motion is not a bounded duration token with a reduced-motion twin.
#[derive(Debug, Clone, Copy, Default, Rule)]
#[rule(
    id = "UX004",
    slug = "flow-motion",
    family = "UX",
    product = "crunk",
    severity = Error,
    tier = Universal,
    scope = Repo,
    fix = Manual,
    version = 1
)]
pub struct Ux004;

/// A QA artifact records a failure, a missing owner or evidence, or an uncovered screen.
#[derive(Debug, Clone, Copy, Default, Rule)]
#[rule(
    id = "UX005",
    slug = "qa-evidence",
    family = "UX",
    product = "crunk",
    severity = Error,
    tier = Universal,
    scope = Repo,
    fix = Manual,
    version = 1
)]
pub struct Ux005;

/// A flow state marked fallible has no edge into an error state.
#[derive(Debug, Clone, Copy, Default, Rule)]
#[rule(
    id = "UX006",
    slug = "flow-no-error-path",
    family = "UX",
    product = "crunk",
    severity = Error,
    tier = Universal,
    scope = Repo,
    fix = Manual,
    version = 1
)]
pub struct Ux006;

/// A flow decision state lacks an outgoing edge for one of its declared branches.
#[derive(Debug, Clone, Copy, Default, Rule)]
#[rule(
    id = "UX007",
    slug = "flow-missing-branch",
    family = "UX",
    product = "crunk",
    severity = Error,
    tier = Universal,
    scope = Repo,
    fix = Manual,
    version = 1
)]
pub struct Ux007;

/// State names that end a flow on purpose.
const TERMINAL_STATES: [&str; 6] = ["done", "end", "exit", "complete", "completed", "success"];

/// True when the pack is switched on for this project.
fn enabled(snap: &Snapshot<Crunk>) -> bool {
    snap.inputs
        .spec
        .as_ref()
        .is_some_and(|s| s.packs.design_cycle)
}

/// Bytes that change when the sitemap changes; empty when the pack is off. (Flows are already in
/// the repo digest.)
pub fn fingerprint(snap: &Snapshot<Crunk>) -> Vec<u8> {
    let Some(spec) = snap.inputs.spec.as_ref().filter(|s| s.packs.design_cycle) else {
        return Vec::new();
    };
    let facts = IaFacts::load(spec);
    let qa = crunk_spec::qa::load_qa(&spec.root);
    format!("design-cycle/2/{:?}/{qa:?}", facts.source).into_bytes()
}

/// The byte offset where one-based `line` of `text` starts.
fn line_start(text: &str, line: usize) -> u32 {
    let offset: usize = text
        .split_inclusive('\n')
        .take(line.saturating_sub(1))
        .map(str::len)
        .sum();
    u32::try_from(offset).unwrap_or(0)
}

/// The flow annotations the pack derives from state names: the terminal states.
fn notes_of(snap: &Snapshot<Crunk>) -> BTreeMap<String, FlowNotes> {
    let Some(flows) = &snap.inputs.flows else {
        return BTreeMap::new();
    };
    flows
        .files
        .iter()
        .map(|(path, flow)| {
            let terminal: BTreeSet<String> = flow
                .nodes
                .iter()
                .filter(|n| {
                    let state = n.split_once(':').map_or(n.as_str(), |(_, s)| s);
                    TERMINAL_STATES.contains(&state.to_lowercase().as_str())
                })
                .cloned()
                .collect();
            (
                path.clone(),
                FlowNotes {
                    terminal,
                    fallible: flow.fallible.iter().cloned().collect(),
                    decisions: flow
                        .decisions
                        .iter()
                        .map(|(node, branches)| (node.clone(), branches.iter().cloned().collect()))
                        .collect(),
                },
            )
        })
        .collect()
}

/// UX001 findings: sitemap routes without a screen.
fn ia_findings(snap: &Snapshot<Crunk>, files: &mut FileInterner) -> Vec<Finding> {
    let Some(spec) = &snap.inputs.spec else {
        return Vec::new();
    };
    let screens: Vec<ScreenRoute> = spec
        .screens
        .values()
        .map(|s| ScreenRoute {
            id: s.id.clone(),
            entry: s.entry.clone(),
        })
        .collect();
    let facts = IaFacts::load(spec);
    let found: Vec<IaFinding> = check_ia(&facts, &screens, Some(&[]))
        .into_iter()
        .filter(|f| matches!(f.issue, IaIssue::RouteWithoutScreen | IaIssue::Schema))
        .collect();
    let Ok(id) = Ux001.meta().rule_id() else {
        return Vec::new();
    };
    let text = facts
        .source
        .as_ref()
        .map(|(_, t)| t.as_str())
        .unwrap_or_default();
    found
        .into_iter()
        .map(|f| {
            let at = TextSize::from(f.line.map_or(0, |l| line_start(text, l)));
            let span = Span::new(files.intern(&f.path), TextRange::at(at, TextSize::from(0)));
            tracing::debug!(path = %f.path, message = %f.message, "UX001 fires");
            if f.issue == IaIssue::Schema {
                let message = format!(
                    "the sitemap cannot be read, so route/screen agreement is undecided: {}",
                    f.message
                );
                return Finding::new(
                    id.clone(),
                    Severity::Unresolved,
                    Some(span),
                    message,
                    &f.path,
                )
                .with_reason(UnresolvedReason::from_code("sitemap-invalid"));
            }
            Finding::new(id.clone(), Severity::Error, Some(span), f.message, &f.path)
        })
        .collect()
}

/// A zero-width span at the start of `path`.
fn file_span(files: &mut FileInterner, path: &str) -> Span {
    Span::new(
        files.intern(path),
        TextRange::at(TextSize::from(0), TextSize::from(0)),
    )
}

/// The findings of one flow-graph rule: every unreadable flow file as Unresolved (`what` names
/// the verdict it blocks), then each `issue` the flow checks report as an error.
fn flow_issue_findings(
    snap: &Snapshot<Crunk>,
    files: &mut FileInterner,
    id: Option<RuleId>,
    issue: FlowIssue,
    what: &str,
) -> Vec<Finding> {
    let (Some(flows), Some(id)) = (&snap.inputs.flows, id) else {
        return Vec::new();
    };
    let mut out: Vec<Finding> = flows
        .problems
        .iter()
        .map(|p| {
            let span = file_span(files, &p.path);
            let message = format!(
                "the flow file cannot be read, so its {what} is undecided: {}",
                p.message
            );
            Finding::new(
                id.clone(),
                Severity::Unresolved,
                Some(span),
                message,
                &p.path,
            )
            .with_reason(UnresolvedReason::from_code("flow-file-invalid"))
        })
        .collect();
    out.extend(
        check_flow_rules(flows, &notes_of(snap), &[])
            .into_iter()
            .filter(|f| f.issue == issue)
            .map(|f| {
                tracing::debug!(path = %f.path, subject = %f.subject, "flow rule fires");
                let span = file_span(files, &f.path);
                Finding::new(id.clone(), Severity::Error, Some(span), f.message, &f.path)
            }),
    );
    out
}

/// UX002 findings: flow states that are dead ends.
fn flow_findings(snap: &Snapshot<Crunk>, files: &mut FileInterner) -> Vec<Finding> {
    let id = Ux002.meta().rule_id().ok();
    flow_issue_findings(snap, files, id, FlowIssue::DeadEnd, "dead ends")
}

/// UX003 findings: flow states no path reaches.
fn unreachable_findings(snap: &Snapshot<Crunk>, files: &mut FileInterner) -> Vec<Finding> {
    let id = Ux003.meta().rule_id().ok();
    flow_issue_findings(snap, files, id, FlowIssue::Unreachable, "reachability")
}

/// UX006 findings: fallible flow states without an error path.
fn no_error_path_findings(snap: &Snapshot<Crunk>, files: &mut FileInterner) -> Vec<Finding> {
    let id = Ux006.meta().rule_id().ok();
    flow_issue_findings(snap, files, id, FlowIssue::NoErrorPath, "error paths")
}

/// UX007 findings: decision states missing a declared branch.
fn missing_branch_findings(snap: &Snapshot<Crunk>, files: &mut FileInterner) -> Vec<Finding> {
    let id = Ux007.meta().rule_id().ok();
    flow_issue_findings(snap, files, id, FlowIssue::MissingBranch, "branches")
}

/// UX004 findings: edges and motions that cannot be trusted.
fn motion_findings(snap: &Snapshot<Crunk>, files: &mut FileInterner) -> Vec<Finding> {
    let Some(flows) = &snap.inputs.flows else {
        return Vec::new();
    };
    let Ok(id) = Ux004.meta().rule_id() else {
        return Vec::new();
    };
    let spec = snap.inputs.spec.as_ref();
    let tokens = spec.and_then(|spec| crunk_tokens::TokenSet::from_spec_with_authored(spec).ok());
    let bound = spec.and_then(|spec| spec.tokens.max_duration_ms);
    check_motion_rules(flows, tokens.as_ref(), bound)
        .into_iter()
        .map(|f| {
            tracing::debug!(path = %f.path, issue = ?f.issue, "UX004 fires");
            let span = file_span(files, &f.path);
            if f.issue == MotionIssue::Unresolved {
                Finding::new(
                    id.clone(),
                    Severity::Unresolved,
                    Some(span),
                    f.message,
                    &f.path,
                )
                .with_reason(UnresolvedReason::from_code("motion-tokens-missing"))
            } else {
                Finding::new(id.clone(), Severity::Error, Some(span), f.message, &f.path)
            }
        })
        .collect()
}

/// UX005 findings: the QA artifacts read against the screens.
fn qa_findings(snap: &Snapshot<Crunk>, files: &mut FileInterner) -> Vec<Finding> {
    let Some(spec) = &snap.inputs.spec else {
        return Vec::new();
    };
    let Ok(id) = Ux005.meta().rule_id() else {
        return Vec::new();
    };
    let set = crunk_spec::qa::load_qa(&spec.root);
    let screens: Vec<String> = spec.screens.keys().cloned().collect();
    check_qa_rules(&set, &screens)
        .into_iter()
        .map(|f| {
            tracing::debug!(path = %f.path, issue = ?f.issue, "UX005 fires");
            let span = file_span(files, &f.path);
            if f.issue == QaIssue::Schema {
                let message = format!(
                    "a QA file cannot be read, so its findings are undecided: {}",
                    f.message
                );
                Finding::new(
                    id.clone(),
                    Severity::Unresolved,
                    Some(span),
                    message,
                    &f.path,
                )
                .with_reason(UnresolvedReason::from_code("qa-file-invalid"))
            } else {
                Finding::new(id.clone(), Severity::Error, Some(span), f.message, &f.path)
            }
        })
        .collect()
}

/// The repo group that emits UX001 to UX007; silent unless `[packs] design_cycle` is on.
pub fn group() -> RepoGroup<Crunk> {
    RepoGroup::new(
        "repo:design-cycle",
        vec![
            Ux001.meta(),
            Ux002.meta(),
            Ux003.meta(),
            Ux004.meta(),
            Ux005.meta(),
            Ux006.meta(),
            Ux007.meta(),
        ],
        |snap: &Snapshot<Crunk>, files: &mut FileInterner| {
            if !enabled(snap) {
                return Vec::new();
            }
            let mut out = ia_findings(snap, files);
            out.extend(flow_findings(snap, files));
            out.extend(unreachable_findings(snap, files));
            out.extend(motion_findings(snap, files));
            out.extend(qa_findings(snap, files));
            out.extend(no_error_path_findings(snap, files));
            out.extend(missing_branch_findings(snap, files));
            out
        },
    )
}
