//! CI002, CI003, CI004, CI005, CI008, CI009 and CI011 over one workflow.

// frob:ticket 01M3Z7157776CWEKRPG8886VJ4

use crate::yaml::Value;
use gob_rules::Severity;

use crate::CiConfig;
use crate::finding::fire;
use crate::workflow::{Job, Workflow, key, run_of, scalar, strings_of, uses_of};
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

/// Registry publish commands: (substring of a `run` line, registry name, supports trusted publishing).
const PUBLISH_COMMANDS: &[(&str, &str, bool)] = &[
    ("cargo publish", "crates.io", true),
    ("npm publish", "npm", true),
    ("pnpm publish", "npm", true),
    ("yarn npm publish", "npm", true),
    ("twine upload", "PyPI", true),
    ("uv publish", "PyPI", true),
    ("poetry publish", "PyPI", true),
    ("gem push", "RubyGems", true),
    ("docker push", "a container registry", false),
    ("dotnet nuget push", "NuGet", false),
];

/// Publish actions: (`uses` prefix, registry name, supports trusted publishing).
const PUBLISH_ACTIONS: &[(&str, &str, bool)] = &[
    ("pypa/gh-action-pypi-publish", "PyPI", true),
    ("rubygems/release-gem", "RubyGems", true),
];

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
    publishes(wf, &jobs, &mut out);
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
fn grants_id_token(v: Option<&Value>) -> bool {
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

/// CI004.
fn concurrency(wf: &Workflow<'_>, jobs: &[Job<'_>], out: &mut Vec<Verdict>) {
    let triggers = wf.triggers();
    let per_job = !jobs.is_empty() && jobs.iter().all(|j| key(j.value, "concurrency").is_some());
    let triggered = triggers.contains("push") || triggers.contains("pull_request");
    if !triggered || wf.has_concurrency() || per_job {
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
fn timeouts(wf: &Workflow<'_>, jobs: &[Job<'_>], cfg: &CiConfig, out: &mut Vec<Verdict>) {
    for job in jobs.iter().filter(|j| !j.is_call()) {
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

/// A publish a step performs: (registry, supports trusted publishing, matched text).
fn publish_of(step: &Value) -> Option<(&'static str, bool, &'static str)> {
    if let Some(uses) = uses_of(step)
        && let Some((p, r, t)) = PUBLISH_ACTIONS
            .iter()
            .find(|(p, _, _)| uses.trim().to_ascii_lowercase().starts_with(p))
    {
        return Some((r, *t, p));
    }
    let run = run_of(step)?;
    // A comment line or a `--dry-run` publishes nothing; a line continuation or a run of blanks
    // between the words (`cargo \` then `publish`) still names the command.
    run.replace("\\\r\n", " ")
        .replace("\\\n", " ")
        .lines()
        .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|l| !l.starts_with('#') && !l.contains("--dry-run"))
        .find_map(|line| {
            PUBLISH_COMMANDS
                .iter()
                .find(|(c, _, _)| line.contains(c))
                .map(|(c, r, t)| (*r, *t, *c))
        })
}

/// True when the `if:` of `v` requires a tag ref: `startsWith(github.ref, 'refs/tags/')`,
/// `github.ref == 'refs/tags/..'` or `github.ref_type == 'tag'`. A negation (`!startsWith`, `!=`)
/// or an `||` alternative is not a gate.
fn tag_gated(v: &Value) -> bool {
    key(v, "if")
        .and_then(scalar)
        .is_some_and(|s| tag_condition(&s))
}

/// `cond` without whitespace, with `"` as `'`, lowercased.
fn squash(cond: &str) -> String {
    cond.chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| {
            if c == '"' {
                '\''
            } else {
                c.to_ascii_lowercase()
            }
        })
        .collect()
}

/// True when the `if:` of `v` requires the event to be a push: `github.event_name == 'push'`
/// with no negation or alternative. Only meaningful beside a tags-only push trigger.
fn push_gated(v: &Value) -> bool {
    let Some(cond) = key(v, "if").and_then(scalar) else {
        return false;
    };
    let c = squash(&cond);
    c.contains("github.event_name=='push'")
        && !["!=", "||", "!contains(", "!startswith("]
            .iter()
            .any(|n| c.contains(n))
}

/// [`tag_gated`] over the condition text.
fn tag_condition(cond: &str) -> bool {
    let c = squash(cond);
    let negated = [
        "!startswith(",
        "!contains(",
        "github.ref!=",
        "github.ref_type!=",
        "!(",
        "==false",
        "!=true",
        "||",
    ]
    .iter()
    .any(|n| c.contains(n));
    let positive = [
        "startswith(github.ref,'refs/tags",
        "contains(github.ref,'refs/tags",
        "github.ref=='refs/tags/",
        "github.ref_type=='tag'",
    ]
    .iter()
    .any(|p| c.contains(p));
    positive && !negated
}

/// The token-like secret names (`NAME` of `secrets.NAME`) mentioned in `text`.
fn token_secrets(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    // Contexts are case-insensitive and `secrets['NAME']` reads the same secret as `secrets.NAME`;
    // the lowercase copy keeps every byte offset of `text`.
    let lower = text.to_ascii_lowercase();
    let reads = lower.match_indices("secrets.").map(|(at, _)| at + 8).chain(
        lower
            .match_indices("secrets[")
            .map(|(at, _)| at + 8)
            .map(|at| at + usize::from(lower[at..].starts_with(['\'', '"']))),
    );
    for start in reads {
        let name: String = text[start..]
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        let up = name.to_ascii_uppercase();
        // The built-in job token is short-lived and scoped by `permissions`; it is not a registry credential.
        if up != "GITHUB_TOKEN"
            && ["TOKEN", "KEY", "PASSWORD"].iter().any(|w| up.contains(w))
            && !found.contains(&name)
        {
            found.push(name);
        }
    }
    found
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

/// CI008 and CI009.
fn publishes(wf: &Workflow<'_>, jobs: &[Job<'_>], out: &mut Vec<Verdict>) {
    let triggers = wf.triggers();
    // A push that lists branches as well as tags still runs on a branch push.
    let push_untagged = triggers.contains("push")
        && wf.trigger_config("push").is_none_or(|c| {
            let only_tags = key(c, "tags").is_some() || key(c, "tags-ignore").is_some();
            let on_branches = key(c, "branches").is_some() || key(c, "branches-ignore").is_some();
            !only_tags || on_branches
        });
    // A dispatch runs from any branch the dispatcher picks, so it is as risky as a branch push;
    // a step guarded by `github.event_name == 'push'` on a tags-only push still never runs from one.
    let push_is_tags = triggers.contains("push") && !push_untagged;
    let risky = triggers.contains("pull_request")
        || triggers.contains("pull_request_target")
        || triggers.contains("workflow_run")
        || triggers.contains("workflow_dispatch")
        || push_untagged;
    let gated = |v: &Value| tag_gated(v) || (push_is_tags && push_gated(v));
    for job in jobs {
        for step in job.steps() {
            let Some((registry, trusted, needle)) = publish_of(step) else {
                continue;
            };
            let range = wf.within_job(job.id, needle);
            if risky && !gated(job.value) && !gated(step) {
                out.push(fire(
                    CI008,
                    Severity::Error,
                    (wf.path, range),
                    format!("job `{}` publishes to {registry} on a trigger that is not limited to release tags; trigger on `push: tags: ['v*']` (or `release`) or gate the step with `if: startsWith(github.ref, 'refs/tags/')`", job.id),
                    format!("{}:{}:publish", wf.path, job.id),
                ));
            }
            if trusted {
                let mut text = strings_of(step);
                for env in [wf.env(), job.env()].into_iter().flatten() {
                    text.push_str(&strings_of(env));
                }
                let secrets = token_secrets(&text);
                let oidc = grants_id_token(job.permissions()) || grants_id_token(wf.permissions());
                if let (Some(secret), false) = (secrets.first(), oidc) {
                    out.push(fire(
                        CI009,
                        Severity::Error,
                        (wf.path, range),
                        format!("job `{}` publishes to {registry} with the long-lived `secrets.{secret}`; register a trusted publisher and add `permissions: id-token: write` to the job", job.id),
                        format!("{}:{}:token", wf.path, job.id),
                    ));
                }
            }
        }
    }
}
