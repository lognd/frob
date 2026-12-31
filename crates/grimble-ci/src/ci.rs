//! CI002, CI003, CI004, CI005, CI008, CI009 and CI011 over one workflow.

// frob:ticket 01M3Z7157776CWEKRPG8886VJ4

use crate::yaml::Value;
use gob_rules::{Severity, UnresolvedReason};

use crate::CiConfig;
use crate::finding::fire;
use crate::workflow::{Job, Workflow, key};
use grimble_verdict::Verdict;

/// Rule id: no least-privilege `permissions`.
pub const CI002: &str = "CI002";
/// Rule id: write permissions granted workflow-wide.
pub const CI003: &str = "CI003";
/// Rule id: no `concurrency` group.
pub const CI004: &str = "CI004";
/// Rule id: a job has no sane `timeout-minutes`.
pub const CI005: &str = "CI005";
/// Rule id: a registry publish outside a tag-gated trigger.
pub const CI008: &str = "CI008";
/// Rule id: a long-lived token where trusted publishing exists.
pub const CI009: &str = "CI009";
/// Rule id: `pull_request_target` without read-only permissions.
pub const CI011: &str = "CI011";

/// Counts of subjects examined by [`check`].
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Subjects {
    /// Jobs judged for CI005.
    pub jobs: usize,
}

/// Findings of the CI rules this module owns for one parsed workflow.
pub(crate) fn check(wf: &Workflow<'_>, cfg: &CiConfig, subjects: &mut Subjects) -> Vec<Verdict> {
    let mut out = Vec::new();
    let jobs = wf.jobs();
    tracing::debug!(path = wf.path, jobs = jobs.len(), "checking workflow");
    subjects.jobs += jobs.iter().filter(|j| !j.is_call()).count();
    permissions(wf, &jobs, &mut out);
    concurrency(wf, &jobs, &mut out);
    timeouts(wf, &jobs, cfg, &mut out);
    crate::publish::publishes(wf, &jobs, &mut out);
    out
}

/// True when permission value `v` grants any write.
fn grants_write(v: &Value) -> bool {
    match v {
        Value::String(s) => s == "write-all",
        Value::Object(m) => m.values().any(|x| x.as_str() == Some("write")),
        _ => false,
    }
}

/// True when `v` grants `id-token: write` (or everything).
pub(crate) fn grants_id_token(v: Option<&Value>) -> bool {
    match v {
        Some(Value::String(s)) => s == "write-all",
        Some(m @ Value::Object(_)) => key(m, "id-token").and_then(Value::as_str) == Some("write"),
        _ => false,
    }
}

/// CI002, CI003 and CI011.
fn permissions(wf: &Workflow<'_>, jobs: &[Job<'_>], out: &mut Vec<Verdict>) {
    let top = wf.permissions();
    let uncovered = top.is_none() && jobs.iter().any(|j| j.permissions().is_none());
    if uncovered {
        out.push(fire(
            CI002,
            Severity::Error,
            (wf.path, wf.top_range("jobs")),
            "the workflow has no top-level `permissions` and not every job sets its own, so the token gets the repository default; add `permissions: contents: read` at the top and widen per job".to_owned(),
            format!("{}:permissions", wf.path),
        ));
    }
    if top.is_some_and(grants_write) {
        out.push(fire(
            CI003,
            Severity::Error,
            (wf.path, wf.top_range("permissions")),
            "the top-level `permissions` grants write to every job; set `contents: read` here and give the one job that needs write its own `permissions`".to_owned(),
            format!("{}:write-permissions", wf.path),
        ));
    }
    if wf.triggers().contains("pull_request_target") {
        let job_write = jobs
            .iter()
            .any(|j| j.permissions().is_some_and(grants_write));
        if uncovered || top.is_some_and(grants_write) || job_write {
            out.push(fire(
                CI011,
                Severity::Error,
                (wf.path, wf.top_range("on")),
                "`pull_request_target` runs with a privileged token on untrusted input without explicit read-only `permissions`; add `permissions: contents: read` to the workflow and every job".to_owned(),
                format!("{}:pull-request-target", wf.path),
            ));
        }
    }
}

/// True when every job (and there is at least one) sets its own `concurrency`.
// frob:ticket 01MB6X5Q17BG9F6M2R8FCZ9KZD
fn every_job_has_concurrency(jobs: &[Job<'_>]) -> bool {
    !jobs.is_empty() && jobs.iter().all(|j| key(j.value, "concurrency").is_some())
}

/// CI004.
// frob:ticket 01MB6X5Q17BG9F6M2R8FCZ9KZD
fn concurrency(wf: &Workflow<'_>, jobs: &[Job<'_>], out: &mut Vec<Verdict>) {
    let triggers = wf.triggers();
    let triggered = triggers.contains("push") || triggers.contains("pull_request");
    if !triggered || wf.has_concurrency() || every_job_has_concurrency(jobs) {
        return;
    }
    out.push(fire(
        CI004,
        Severity::Error,
        (wf.path, wf.top_range("on")),
        "the workflow has no `concurrency`, so superseded runs keep burning minutes; add `concurrency: { group: ${{ github.workflow }}-${{ github.ref }}, cancel-in-progress: true }`".to_owned(),
        format!("{}:concurrency", wf.path),
    ));
}

/// CI005.
// frob:ticket 01M99N5QVZZDYNTRSTDR8KF97M
fn timeouts(wf: &Workflow<'_>, jobs: &[Job<'_>], cfg: &CiConfig, out: &mut Vec<Verdict>) {
    for job in jobs.iter().filter(|j| !j.is_call()) {
        if let Some(Value::String(s)) = key(job.value, "timeout-minutes")
            && s.contains("${{")
        {
            // An expression is only known at run time, so the bound cannot be checked here.
            out.push(Verdict::unresolved(
                CI005,
                UnresolvedReason::DynamicUnresolvable,
                (wf.path, wf.job_range(job.id)),
                format!(
                    "job `{}` sets `timeout-minutes` to the expression `{s}`, which is only known at run time, so its bound is unchecked, not clean",
                    job.id
                ),
                format!("{}:{}:timeout", wf.path, job.id),
            ));
            continue;
        }
        let message = match key(job.value, "timeout-minutes") {
            None => Some(format!(
                "job `{}` has no `timeout-minutes`, so a hung step runs for six hours; add `timeout-minutes: {}`",
                job.id,
                cfg.max_timeout.min(30)
            )),
            Some(Value::Number(n))
                if n.as_f64().is_some_and(|m| m > f64::from(cfg.max_timeout)) =>
            {
                Some(format!(
                    "job `{}` allows {n} minutes, above the {} minute limit; lower `timeout-minutes` to a measured bound",
                    job.id, cfg.max_timeout
                ))
            }
            // `.inf` and `.nan` parse as text here; neither is a bound.
            Some(Value::String(s))
                if !s.contains("${{") && unbounded_timeout(s, f64::from(cfg.max_timeout)) =>
            {
                Some(format!(
                    "job `{}` allows `{s}` minutes, which is no bound; lower `timeout-minutes` to a measured number",
                    job.id
                ))
            }
            Some(_) => None,
        };
        if let Some(message) = message {
            out.push(fire(
                CI005,
                Severity::Error,
                (wf.path, wf.job_range(job.id)),
                message,
                format!("{}:{}:timeout", wf.path, job.id),
            ));
        }
    }
}

/// True when the text `s` is a number above `max`, or `NaN`, including the YAML spellings `.inf` and `.nan`.
fn unbounded_timeout(s: &str, max: f64) -> bool {
    let t = s.trim().to_ascii_lowercase();
    if matches!(
        t.as_str(),
        ".inf" | "+.inf" | "inf" | ".nan" | "-.nan" | "+.nan" | "nan"
    ) {
        return true;
    }
    t.parse::<f64>().is_ok_and(|m| m.is_nan() || m > max)
}
