//! CI008 and CI009: registry publishes found by command, not by text.
//!
//! A `run:` script is read with the shell parser (`crate::shell`), so `cargo +nightly -q publish`,
//! `"$CARGO" publish` (with `CARGO` set in an `env:` mapping), quoting, line continuations and
//! commands inside `$( )` all resolve to the same argv, while a comment or an `echo` naming the
//! command does not match. `--dry-run` counts only as an argument of the publishing command itself.
//! `if:` conditions are parsed with `crate::expr` and judged by their structure.

// frob:ticket 01M99NCHG962KS16EGCW3CQWXE
// frob:ticket 01M99NCPB19MXHEDHHJ7R9M0B6
// frob:ticket 01M99NCQPHYAJH51KP93YCHNME

use gob_rules::Severity;
use grimble_verdict::Verdict;

use crate::ci::{CI008, CI009, grants_id_token};
use crate::expr::{self, Expr, Lit};
use crate::finding::fire;
use crate::shell::Env;
use crate::verbs::{Call, calls_in};
use crate::workflow::{
    Job, Workflow, key, literal_env, run_of, scalar, strings_of, uses_of, with_of,
};
use crate::yaml::Value;

/// One way of publishing: the program, the subcommand words after its global options, and what
/// the publish reaches.
struct Target {
    /// Program file name.
    program: &'static str,
    /// Subcommand words, in order.
    sub: &'static [&'static str],
    /// Registry name for messages.
    registry: &'static str,
    /// True when the registry supports trusted publishing.
    trusted: bool,
    /// Global options of the program that take a value (skipped with their value).
    value_flags: &'static [&'static str],
    /// A flag that must be present for the command to publish (`docker buildx build --push`).
    needs_flag: Option<&'static str>,
}

/// Every publishing command the scan knows.
const TARGETS: &[Target] = &[
    t(
        "cargo",
        &["publish"],
        "crates.io",
        true,
        &["-Z", "--config", "-C", "--color"],
        None,
    ),
    t(
        "npm",
        &["publish"],
        "npm",
        true,
        &[
            "--registry",
            "--prefix",
            "--userconfig",
            "--workspace",
            "-w",
        ],
        None,
    ),
    t(
        "pnpm",
        &["publish"],
        "npm",
        true,
        &["--filter", "-F", "-C", "--dir"],
        None,
    ),
    t("yarn", &["npm", "publish"], "npm", true, &["--cwd"], None),
    t("twine", &["upload"], "PyPI", true, &[], None),
    t(
        "uv",
        &["publish"],
        "PyPI",
        true,
        &["--directory", "--project", "--config-file"],
        None,
    ),
    t(
        "poetry",
        &["publish"],
        "PyPI",
        true,
        &["-C", "--directory", "-P", "--project"],
        None,
    ),
    t("gem", &["push"], "RubyGems", true, &[], None),
    t(
        "docker",
        &["push"],
        "a container registry",
        false,
        DOCKER_FLAGS,
        None,
    ),
    t(
        "docker",
        &["image", "push"],
        "a container registry",
        false,
        DOCKER_FLAGS,
        None,
    ),
    t(
        "docker",
        &["build"],
        "a container registry",
        false,
        DOCKER_FLAGS,
        Some("--push"),
    ),
    t(
        "docker",
        &["buildx", "build"],
        "a container registry",
        false,
        DOCKER_FLAGS,
        Some("--push"),
    ),
    t("dotnet", &["nuget", "push"], "NuGet", false, &[], None),
];

/// Global options of `docker` that take a value.
const DOCKER_FLAGS: &[&str] = &[
    "--context",
    "-c",
    "-H",
    "--host",
    "--log-level",
    "-l",
    "--config",
];

/// Build one [`Target`].
const fn t(
    program: &'static str,
    sub: &'static [&'static str],
    registry: &'static str,
    trusted: bool,
    value_flags: &'static [&'static str],
    needs_flag: Option<&'static str>,
) -> Target {
    Target {
        program,
        sub,
        registry,
        trusted,
        value_flags,
        needs_flag,
    }
}

/// Publish actions by exact `owner/repo`: (id, registry, trusted publishing, input that must be truthy).
const ACTIONS: &[(&str, &str, bool, Option<&str>)] = &[
    ("pypa/gh-action-pypi-publish", "PyPI", true, None),
    ("rubygems/release-gem", "RubyGems", true, None),
    ("js-devtools/npm-publish", "npm", true, None),
    (
        "docker/build-push-action",
        "a container registry",
        false,
        Some("push"),
    ),
];

/// A publish a step performs.
pub(crate) struct Publish {
    /// Registry name.
    pub registry: &'static str,
    /// True when the registry supports trusted publishing.
    pub trusted: bool,
    /// Text on the step's own line, to anchor the finding.
    pub needle: String,
}

/// The positional words of `args`: `+toolchain` words, options and the values of
/// `value_flags` are skipped.
fn positionals<'a>(args: &'a [String], value_flags: &[&str]) -> Vec<&'a str> {
    let mut out = Vec::new();
    let mut it = args.iter().map(String::as_str);
    while let Some(w) = it.next() {
        if value_flags.contains(&w) {
            it.next();
        } else if !w.starts_with('-') && !w.starts_with('+') {
            out.push(w);
        }
    }
    out
}

/// True when `call` asks for a dry run: `--dry-run` (not `=false`), or `-n` for cargo.
fn is_dry_run(call: &Call) -> bool {
    call.args.iter().any(|a| {
        a == "--dry-run"
            || a.strip_prefix("--dry-run=")
                .is_some_and(|v| !matches!(v, "false" | "0" | "no" | "off"))
            || (call.name() == "cargo" && a == "-n")
    })
}

/// The target `call` publishes to, when it does and is not a dry run.
fn publishes_to(call: &Call) -> Option<(&'static str, bool, String)> {
    if is_dry_run(call) {
        return None;
    }
    let dynamic = call.is_dynamic();
    let name = call.name();
    TARGETS
        .iter()
        .filter(|tg| (dynamic && dynamic_sub(tg)) || tg.program == name)
        .find_map(|tg| {
            let words = positionals(&call.args, tg.value_flags);
            let matches = words.len() >= tg.sub.len()
                && words.iter().zip(tg.sub).all(|(a, b)| a == b)
                && tg
                    .needs_flag
                    .is_none_or(|f| call.args.iter().any(|a| a == f));
            matches.then(|| (tg.registry, tg.trusted, tg.sub.join(" ")))
        })
}

/// True when a target is distinctive enough to match behind an unresolved program word
/// (`$TOOL publish`); `push` alone could be `git push`.
fn dynamic_sub(tg: &Target) -> bool {
    tg.needs_flag.is_none() && tg.sub != ["push"] && tg.program != "docker"
}

// frob:ticket 01M99NCHG962KS16EGCW3CQWXE
/// The publish a `uses:` step performs.
fn action_publish(step: &Value) -> Option<Publish> {
    let (name, registry, trusted, input) = publish_action(step)?;
    input_is_on(step, *input)?.then(|| Publish {
        registry,
        trusted: *trusted,
        needle: (*name).to_owned(),
    })
}

// frob:ticket 01M99NCHG962KS16EGCW3CQWXE
/// The `ACTIONS` entry the step's `uses:` names, ignoring the version after `@`.
fn publish_action(
    step: &Value,
) -> Option<&'static (&'static str, &'static str, bool, Option<&'static str>)> {
    let uses = uses_of(step)?.trim().to_ascii_lowercase();
    let id = uses.split('@').next().unwrap_or(&uses);
    ACTIONS.iter().find(|(n, ..)| *n == id)
}

// frob:ticket 01M99NCHG962KS16EGCW3CQWXE
/// Whether the step's gating `with:` input is on; `None` when it is required but absent, and
/// `Some(true)` when the action needs no input.
fn input_is_on(step: &Value, input: Option<&str>) -> Option<bool> {
    let Some(input) = input else {
        return Some(true);
    };
    let value = with_of(step, input)?.to_ascii_lowercase();
    Some(!matches!(value.trim(), "" | "false" | "0" | "null"))
}

// frob:ticket 01M99NCHG962KS16EGCW3CQWXE
/// The publish a `run:` step performs, reading its script with the shell parser.
fn command_publish(run: &str, env: &Env) -> Option<Publish> {
    let found = calls_in(run, env, &[]);
    found.found.iter().find_map(|call| {
        publishes_to(call).map(|(registry, trusted, needle)| Publish {
            registry,
            trusted,
            needle,
        })
    })
}

// frob:ticket 01M99NCHG962KS16EGCW3CQWXE
/// A publish a step performs; `env` holds the literal environment visible to the step.
pub(crate) fn publish_of(step: &Value, env: &Env) -> Option<Publish> {
    action_publish(step).or_else(|| command_publish(run_of(step)?, env))
}

// frob:ticket 01M99NCPB19MXHEDHHJ7R9M0B6
/// Judge a tag gate: `(true when the condition holds, true when it fails)` as to "the ref is a
/// release tag".
fn tag_leaf(e: &Expr) -> (bool, bool) {
    let hit = match e {
        Expr::Call(name, args) if name == "startswith" => matches!(
            args.as_slice(),
            [Expr::Ctx(p), Expr::Lit(Lit::Str(s))]
                if p.join(".") == "github.ref" &&s.to_ascii_lowercase().starts_with("refs/tags")
        ),
        other => other.eq_ctx_str().is_some_and(|(path, v)| {
            (path == "github.ref" && v.starts_with("refs/tags/"))
                || (path == "github.ref_type" && v == "tag")
        }),
    };
    (hit, false)
}

/// True when `e` is `github.event_name == 'push'`.
fn is_push_event(e: &Expr) -> bool {
    e.eq_ctx_str()
        .is_some_and(|(path, v)| path == "github.event_name" && v == "push")
}

// frob:ticket 01M99NCPB19MXHEDHHJ7R9M0B6
/// True when the `if:` of `holder` is true only for a release tag (or, with `push_is_tags`, only
/// for a push event of a tags-only trigger). An `if:` this module cannot parse proves nothing.
fn gated(holder: &Value, push_is_tags: bool) -> bool {
    let leaf = |e: &Expr| {
        let (t, f) = tag_leaf(e);
        (t || (push_is_tags && is_push_event(e)), f)
    };
    key(holder, "if")
        .and_then(scalar)
        .and_then(|s| expr::parse(&s))
        .is_some_and(|e| e.when_true(&leaf))
}

// frob:ticket 01M99NCQPHYAJH51KP93YCHNME
/// The secrets (`NAME`, or `*` for a dynamic read) that the `${{ }}` expressions in `text` read.
/// The job token `GITHUB_TOKEN` is short-lived and scoped by `permissions`, so it is not one.
fn secret_reads(text: &str) -> Vec<String> {
    let (parsed, raw) = expr::spans(text);
    let mut found: Vec<String> = Vec::new();
    for e in &parsed {
        for path in e.contexts() {
            if path.first().map(String::as_str) != Some("secrets") {
                continue;
            }
            let name = match path.get(1).map(String::as_str) {
                Some("github_token") => continue,
                Some("[]" | "*") | None => "*".to_owned(),
                Some(n) => n.to_ascii_uppercase(),
            };
            if !found.contains(&name) {
                found.push(name);
            }
        }
    }
    if raw
        .iter()
        .any(|r| r.to_ascii_lowercase().contains("secrets"))
        && !found.contains(&"*".to_owned())
    {
        found.push("*".to_owned());
    }
    found
}

/// The trigger facts CI008 needs.
struct Triggers {
    /// A trigger that can run the workflow from a branch or a pull request.
    risky: bool,
    /// The only push trigger is for tags.
    push_is_tags: bool,
}

// frob:ticket 01M99NCPB19MXHEDHHJ7R9M0B6
/// Read the `on:` block of `wf`.
fn triggers_of(wf: &Workflow<'_>) -> Triggers {
    let triggers = wf.triggers();
    // A push that lists branches as well as tags still runs on a branch push.
    let push_untagged = triggers.contains("push")
        && wf.trigger_config("push").is_none_or(|c| {
            let only_tags = key(c, "tags").is_some() || key(c, "tags-ignore").is_some();
            let on_branches = key(c, "branches").is_some() || key(c, "branches-ignore").is_some();
            !only_tags || on_branches
        });
    // A dispatch runs from any branch the dispatcher picks, so it is as risky as a branch push.
    Triggers {
        push_is_tags: triggers.contains("push") && !push_untagged,
        risky: [
            "pull_request",
            "pull_request_target",
            "workflow_run",
            "workflow_dispatch",
        ]
        .iter()
        .any(|t| triggers.contains(*t))
            || push_untagged,
    }
}

// frob:ticket 01M99NCQPHYAJH51KP93YCHNME
/// CI009 for one publishing step, or None.
fn token_finding(wf: &Workflow<'_>, job: &Job<'_>, step: &Value, p: &Publish) -> Option<Verdict> {
    if !p.trusted || grants_id_token(job.permissions()) || grants_id_token(wf.permissions()) {
        return None;
    }
    let mut text = strings_of(step);
    for env in [wf.env(), job.env()].into_iter().flatten() {
        text.push_str(&strings_of(env));
    }
    let secrets = secret_reads(&text);
    let secret = secrets.first()?;
    let what = if secret == "*" {
        "secrets read through `secrets[..]` or `toJSON(secrets)`".to_owned()
    } else {
        format!("the long-lived `secrets.{secret}`")
    };
    Some(fire(
        CI009,
        Severity::Error,
        (wf.path, wf.within_job(job.id, &p.needle)),
        format!(
            "job `{}` publishes to {} with {what}; register a trusted publisher and add `permissions: id-token: write` to the job",
            job.id, p.registry
        ),
        format!("{}:{}:token", wf.path, job.id),
    ))
}

// frob:ticket 01M99NCPB19MXHEDHHJ7R9M0B6
/// CI008 for one publishing step, or None.
fn gate_finding(
    wf: &Workflow<'_>,
    job: &Job<'_>,
    step: &Value,
    p: &Publish,
    t: &Triggers,
) -> Option<Verdict> {
    if !t.risky || gated(job.value, t.push_is_tags) || gated(step, t.push_is_tags) {
        return None;
    }
    Some(fire(
        CI008,
        Severity::Error,
        (wf.path, wf.within_job(job.id, &p.needle)),
        format!(
            "job `{}` publishes to {} on a trigger that is not limited to release tags; trigger on `push: tags: ['v*']` (or `release`) or gate the step with `if: startsWith(github.ref, 'refs/tags/')`",
            job.id, p.registry
        ),
        format!("{}:{}:publish", wf.path, job.id),
    ))
}

// frob:ticket 01M99NCHG962KS16EGCW3CQWXE
/// CI008 and CI009.
pub(crate) fn publishes(wf: &Workflow<'_>, jobs: &[Job<'_>], out: &mut Vec<Verdict>) {
    let t = triggers_of(wf);
    for job in jobs {
        for step in job.steps() {
            let env = literal_env(&[wf.env(), job.env(), key(step, "env")]);
            let Some(p) = publish_of(step, &env) else {
                continue;
            };
            out.extend(gate_finding(wf, job, step, &p, &t));
            out.extend(token_finding(wf, job, step, &p));
        }
    }
}
