//! UX008 to UX012: the design-cycle pack's research-evidence and post-launch checks, wired into
//! `crunk check`. Opt-in with the rest of the pack (`[packs] design_cycle = true`); the judgement
//! is [`crunk_rules::ux::research`] and [`crunk_rules::proc_metrics`], so this module gathers the
//! project's facts, takes today's date from the run's clock and turns the findings into rule
//! findings. The pure checks never read a clock; [`crate::CheckOptions::clock`] supplies one.
//!
//! - UX008 `research-evidence`: a persona or journey that cites no research, or cites research
//!   that does not exist, or a journey that names a persona that does not exist.
//! - UX009 `research-stale`: a research note older than [`STALE_DAYS`] days.
//! - UX010 `metric-step-event`: a flow step no metric gives an analytics event (live phase only).
//! - UX011 `experiment-guardrail`: an experiment with no guardrail metric, or one that names a
//!   metric that does not exist (live phase only).
//! - UX012 `experiment-stale`: an experiment that has run past its `max_age_days` (live phase only).
//!
//! A load problem in a research or metric file makes the rules it blocks Unresolved. A project
//! without the artifacts is silent, and so is a run that was given no clock.
//!
//! Not checked, because the loaded design data does not carry the input: that a screen cites a
//! persona or job (the screen file has no such field), that a metric's `goal` is a declared goal
//! (no file declares goals) and that an experiment variant is a declared component variant (a
//! component declares axis values, not named variants). The metric checks are handed what the
//! artifacts themselves name for those three, so none of them can fire.

// frob:ticket 01M912BCVEZBNHAVBT4J83C68P

use std::collections::BTreeSet;
use std::path::Path;

use crunk_rules::proc_metrics::{MetricContext, MetricFinding, MetricIssue, check_metric_rules};
use crunk_rules::ux::research::{ResearchFinding, ResearchIssue, check_research_rules};
use crunk_spec::metrics::{MetricSet, load_metrics};
use crunk_spec::phase::Phase;
use crunk_spec::research::{Date, load_research};
use crunk_spec::{DEFAULT_PHASE, read_design_file, read_phase};
use gob_check::{RepoGroup, Snapshot};
use gob_rules::{Finding, Rule, RuleMeta, Severity, UnresolvedReason};
use gob_text::FileInterner;

use crate::Crunk;
use crate::design_cycle::{enabled, file_span};

/// A research note older than this many days is stale.
pub const STALE_DAYS: u32 = 365;

/// A persona or journey cites no research, or something that does not exist.
#[derive(Debug, Clone, Copy, Default, Rule)]
#[rule(
    id = "UX008",
    slug = "research-evidence",
    family = "UX",
    product = "crunk",
    severity = Error,
    tier = Universal,
    scope = Repo,
    fix = Manual,
    version = 1
)]
pub struct Ux008;

/// A research note is older than the staleness window.
#[derive(Debug, Clone, Copy, Default, Rule)]
#[rule(
    id = "UX009",
    slug = "research-stale",
    family = "UX",
    product = "crunk",
    severity = Error,
    tier = Universal,
    scope = Repo,
    fix = Manual,
    version = 1
)]
pub struct Ux009;

/// A flow step has no analytics event, in a live project.
#[derive(Debug, Clone, Copy, Default, Rule)]
#[rule(
    id = "UX010",
    slug = "metric-step-event",
    family = "UX",
    product = "crunk",
    severity = Error,
    tier = Universal,
    scope = Repo,
    fix = Manual,
    version = 1
)]
pub struct Ux010;

/// An experiment has no guardrail metric, or one that does not exist, in a live project.
#[derive(Debug, Clone, Copy, Default, Rule)]
#[rule(
    id = "UX011",
    slug = "experiment-guardrail",
    family = "UX",
    product = "crunk",
    severity = Error,
    tier = Universal,
    scope = Repo,
    fix = Manual,
    version = 1
)]
pub struct Ux011;

/// An experiment has run past its maximum age, in a live project.
#[derive(Debug, Clone, Copy, Default, Rule)]
#[rule(
    id = "UX012",
    slug = "experiment-stale",
    family = "UX",
    product = "crunk",
    severity = Error,
    tier = Universal,
    scope = Repo,
    fix = Manual,
    version = 1
)]
pub struct Ux012;

/// The run's date, or `None` when the run had no clock.
fn today(snap: &Snapshot<Crunk>) -> Option<Date> {
    snap.inputs
        .today
        .and_then(|day| Date::parse(&day.to_string()))
}

/// The phase `crunk.toml` declares under `root`, the default when it declares none or cannot be
/// read (the spec load has already refused a file that is not valid TOML).
fn phase_of(root: &Path) -> Phase {
    let path = root.join("crunk.toml");
    read_design_file(&path)
        .ok()
        .and_then(|text| read_phase(&text, &path).ok())
        .map_or(DEFAULT_PHASE, |resolved| resolved.phase)
}

/// Bytes that change when the research, the metrics, the phase or the date change; empty when the
/// pack is off or the run has no date.
pub fn fingerprint(snap: &Snapshot<Crunk>) -> Vec<u8> {
    let Some(spec) = snap.inputs.spec.as_ref().filter(|s| s.packs.design_cycle) else {
        return Vec::new();
    };
    let research = load_research(&spec.root);
    let metrics = load_metrics(&spec.root);
    let phase = phase_of(&spec.root);
    let today = snap.inputs.today;
    format!("research-pack/1/{today:?}/{phase}/{research:?}/{metrics:?}").into_bytes()
}

/// One Unresolved finding for a file the rule's checks could not read.
fn unresolved(
    meta: &RuleMeta,
    files: &mut FileInterner,
    path: &str,
    message: String,
    reason: &str,
) -> Option<Finding> {
    let id = meta.rule_id().ok()?;
    let span = file_span(files, path);
    Some(
        Finding::new(id, Severity::Unresolved, Some(span), message, path)
            .with_reason(UnresolvedReason::from_code(reason)),
    )
}

/// One Error finding of `meta` at the start of `path`.
fn error(
    meta: &RuleMeta,
    files: &mut FileInterner,
    path: &str,
    message: String,
) -> Option<Finding> {
    let id = meta.rule_id().ok()?;
    let span = file_span(files, path);
    Some(Finding::new(id, Severity::Error, Some(span), message, path))
}

/// The rule a research finding belongs to; `None` for the kinds this pack cannot produce (the
/// screen citations are not read) and for a load problem, which blocks every research rule.
fn research_rule(issue: ResearchIssue) -> Option<&'static RuleMeta> {
    match issue {
        ResearchIssue::NoEvidence | ResearchIssue::Dangling => Some(Ux008.meta()),
        ResearchIssue::Stale => Some(Ux009.meta()),
        ResearchIssue::Schema | ResearchIssue::ScreenUncited => None,
    }
}

/// UX008 and UX009 findings: the research artifacts read against today's date.
fn research_findings(snap: &Snapshot<Crunk>, files: &mut FileInterner) -> Vec<Finding> {
    let (Some(spec), Some(today)) = (&snap.inputs.spec, today(snap)) else {
        return Vec::new();
    };
    let set = load_research(&spec.root);
    let found: Vec<ResearchFinding> =
        check_research_rules(&set, &[], &BTreeSet::new(), today, STALE_DAYS);
    let mut out = Vec::new();
    for f in &found {
        tracing::debug!(path = %f.path, issue = ?f.issue, "research rule fires");
        if f.issue == ResearchIssue::Schema {
            let message = format!(
                "a research file cannot be read, so its evidence is undecided: {}",
                f.message
            );
            for meta in [Ux008.meta(), Ux009.meta()] {
                out.extend(unresolved(
                    meta,
                    files,
                    &f.path,
                    message.clone(),
                    "research-file-invalid",
                ));
            }
        }
        if let Some(meta) = research_rule(f.issue) {
            out.extend(error(meta, files, &f.path, f.message.clone()));
        }
    }
    out
}

/// The rule a metric finding belongs to; `None` for a load problem and for the kinds that cannot
/// fire (the goals and variants handed to the check are the ones the artifacts name).
fn metric_rule(issue: MetricIssue) -> Option<&'static RuleMeta> {
    match issue {
        MetricIssue::StepNoEvent => Some(Ux010.meta()),
        MetricIssue::NoGuardrail | MetricIssue::Dangling => Some(Ux011.meta()),
        MetricIssue::Stale => Some(Ux012.meta()),
        MetricIssue::Schema | MetricIssue::UnknownVariant => None,
    }
}

/// The context the metric checks compare against: the flow steps the project's flows declare, and
/// the goals and variants the artifacts themselves name (see the module docs).
fn metric_context(
    snap: &Snapshot<Crunk>,
    set: &MetricSet,
    phase: Phase,
    today: Date,
) -> MetricContext {
    let flow_steps = snap
        .inputs
        .flows
        .as_ref()
        .map_or_else(BTreeSet::new, |flows| {
            flows
                .files
                .iter()
                .flat_map(|(_, flow)| flow.nodes.iter().cloned())
                .collect()
        });
    MetricContext {
        phase,
        today,
        flow_steps,
        variants: set
            .experiments
            .iter()
            .flat_map(|(_, x)| x.variants.iter().map(|v| (x.component.clone(), v.clone())))
            .collect(),
        goals: set
            .metrics
            .iter()
            .filter_map(|(_, m)| m.goal.clone())
            .collect(),
    }
}

/// UX010 to UX012 findings: the metric and experiment artifacts of a live project.
fn metric_findings(snap: &Snapshot<Crunk>, files: &mut FileInterner) -> Vec<Finding> {
    let (Some(spec), Some(today)) = (&snap.inputs.spec, today(snap)) else {
        return Vec::new();
    };
    let set = load_metrics(&spec.root);
    let ctx = metric_context(snap, &set, phase_of(&spec.root), today);
    let found: Vec<MetricFinding> = check_metric_rules(&set, &ctx);
    let mut out = Vec::new();
    for f in &found {
        tracing::debug!(path = %f.path, issue = ?f.issue, "metric rule fires");
        if f.issue == MetricIssue::Schema {
            let message = format!(
                "a metric or experiment file cannot be read, so its checks are undecided: {}",
                f.message
            );
            for meta in [Ux010.meta(), Ux011.meta(), Ux012.meta()] {
                out.extend(unresolved(
                    meta,
                    files,
                    &f.path,
                    message.clone(),
                    "metric-file-invalid",
                ));
            }
        }
        if let Some(meta) = metric_rule(f.issue) {
            out.extend(error(meta, files, &f.path, f.message.clone()));
        }
    }
    out
}

/// The repo group that emits UX008 to UX012; silent unless `[packs] design_cycle` is on.
pub fn group() -> RepoGroup<Crunk> {
    RepoGroup::new(
        "repo:research-pack",
        vec![
            Ux008.meta(),
            Ux009.meta(),
            Ux010.meta(),
            Ux011.meta(),
            Ux012.meta(),
        ],
        |snap: &Snapshot<Crunk>, files: &mut FileInterner| {
            if !enabled(snap) {
                return Vec::new();
            }
            let mut out = research_findings(snap, files);
            out.extend(metric_findings(snap, files));
            out
        },
    )
}
