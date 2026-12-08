//! CI016: a privileged workflow runs frob, grimble or crunk with trust that is not `--trust-from`
//! a protected ref.
//!
//! A `pull_request_target` or `workflow_run` workflow holds a write token and secrets while it may
//! check out attacker-chosen files, so a check that reads its trust from the working tree (the
//! lock the pull request itself edits) lets the pull request grant itself tool execution. The only
//! CI trust flag is `check --trust-from <ref>`, which reads the lock at the ref (security.md 2.3
//! and 2.11, D82). The scan reads `run:` scripts with the shell parser (`crate::verbs::calls_in`):
//!
//! - fires on `check` with no `--trust-from`, on `--trust-from` a ref that names the pull request
//!   head, on any other `--trust*` flag, and on the `trust` verb;
//! - treats a `--trust-from` value as protected only when the workflow text or `CiConfig` proves
//!   it: `github.event.pull_request.base.sha` (an immutable base commit), a commit id, or a branch
//!   listed in `CiConfig::protected_refs`. A branch name (`main`, `origin/main`, `github.base_ref`,
//!   the default branch) says nothing about branch protection, which only the host knows, so it is
//!   Unresolved with that reason;
//! - is Unresolved when the ref is an expression or variable this scan cannot resolve, or when an
//!   `if:` guards the step on `head.repo.fork` or `ref_protected`. The `if:` is parsed
//!   (`crate::expr`) and counts as a guard only when its truth implies the guard, so
//!   `always() || head.repo.fork` is not one;
//! - reads through `sudo`, `env`, `timeout`, `nohup`, `xargs` and similar wrappers, `bash -c '..'`,
//!   `cargo run -p frob -- ..` and `frob.exe` / `.\frob` spellings, and is Unresolved when a heredoc
//!   never closes; it does not follow a script file (`./ci.sh`) or an alias;
//! - skips `check --skip-tools` (no tool runs, so there is nothing to trust) and every workflow
//!   that is not triggered by a privileged event.

// frob:ticket 01M5F010V5GV0B7KJ7M5QQG70Q
// frob:ticket 01M99NCQ08Z8RPPJAR9PP45K78

use gob_rules::{Severity, UnresolvedReason};
use grimble_verdict::Verdict;

use crate::CiConfig;
use crate::expr::{self, Expr};
use crate::finding::fire;
use crate::supply::{PRIVILEGED_TRIGGERS, names_head};
use crate::verbs::{Call, calls_in};
use crate::workflow::{Workflow, key, literal_env, run_of, scalar};

/// Rule id: privileged workflow trust must come from a protected ref.
pub const CI016: &str = "CI016";

/// The programs whose trust CI016 judges.
const PROGRAMS: [&str; 3] = ["frob", "grimble", "crunk"];

/// Refs git itself resolves to the checked-out head.
const HEAD_REFS: [&str; 4] = ["HEAD", "FETCH_HEAD", "MERGE_HEAD", "ORIG_HEAD"];

/// What a `--trust-from` value names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RefKind {
    /// A ref the base repository controls.
    Protected,
    /// The pull request head or a pull request ref.
    Head,
    /// An expression or variable this scan cannot resolve.
    Unknown,
}

/// What one invocation does about trust.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Trust {
    /// Nothing to report.
    Fine,
    /// The invocation breaks the rule, with the reason and the text to anchor the finding on.
    Bad(String, String),
    /// The invocation cannot be judged, with the reason and the anchor text.
    Unknown(String, String),
}

// frob:ticket 01M99NCQ08Z8RPPJAR9PP45K78
/// A ref with the spellings of the same branch folded together (`refs/heads/main`, `origin/main`).
fn branch_name(value: &str) -> &str {
    let v = value.trim();
    let v = v.strip_prefix("refs/remotes/").unwrap_or(v);
    let v = v.strip_prefix("refs/heads/").unwrap_or(v);
    v.strip_prefix("origin/").unwrap_or(v)
}

/// True when `value` is a commit id (7 to 40 hex digits), which no branch push can move.
fn is_commit_id(value: &str) -> bool {
    (7..=40).contains(&value.len()) && value.chars().all(|c| c.is_ascii_hexdigit())
}

// frob:ticket 01M99NCQ08Z8RPPJAR9PP45K78
/// True when `value` is exactly the context `github.event.pull_request.base.sha`.
fn is_base_sha(value: &str) -> bool {
    expr::parse(value).is_some_and(
        |e| matches!(&e, Expr::Ctx(p) if p.join(".") == "github.event.pull_request.base.sha"),
    )
}

// frob:ticket 01M99NCQ08Z8RPPJAR9PP45K78
/// Classify the value of `--trust-from`.
fn classify(value: &str, cfg: &CiConfig) -> RefKind {
    let value = value.trim();
    if value.is_empty() {
        return RefKind::Unknown;
    }
    let lower = value.to_ascii_lowercase();
    if value.contains('$') {
        return if names_head(value) || lower.contains("github_head_ref") {
            RefKind::Head
        } else if is_base_sha(value) {
            RefKind::Protected
        } else {
            RefKind::Unknown
        };
    }
    // `HEAD~1`, `HEAD^` and `@` still name the checked-out head.
    let stem = value.split(['~', '^', '@']).next().unwrap_or(value);
    let is_head_ref = stem.is_empty() || HEAD_REFS.iter().any(|h| h.eq_ignore_ascii_case(stem));
    if is_head_ref || lower.contains("refs/pull/") || lower.starts_with("pull/") {
        RefKind::Head
    } else if is_commit_id(value)
        || cfg
            .protected_refs
            .iter()
            .any(|r| branch_name(r) == branch_name(value))
    {
        RefKind::Protected
    } else {
        RefKind::Unknown
    }
}

/// Every value of `--trust-from` in `args` (`--trust-from X` or `--trust-from=X`), `""` for one
/// that has none.
fn trust_from_values(args: &[String]) -> Vec<String> {
    let mut found = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--trust-from" {
            found.push(it.next().cloned().unwrap_or_default());
        } else if let Some(v) = a.strip_prefix("--trust-from=") {
            found.push(v.to_owned());
        }
    }
    found
}

/// Judge one invocation; `guarded` is true when an `if:` gates its step or job on the PR origin.
fn judge(call: &Call, guarded: bool, cfg: &CiConfig) -> Trust {
    let name = call.name();
    match call.verb() {
        Some("trust") => {
            return Trust::Bad(
                format!(
                    "`{name} trust` extends trust from a privileged workflow; CI trusts only through `check --trust-from <protected ref>`"
                ),
                "trust".to_owned(),
            );
        }
        Some("check") => {}
        _ => return Trust::Fine,
    }
    if let Some(flag) = call
        .args
        .iter()
        .find(|a| a.starts_with("--trust") && !a.starts_with("--trust-from"))
    {
        let flag = flag.split('=').next().unwrap_or(flag).to_owned();
        return Trust::Bad(
            format!(
                "`{name} check {flag}` grants trust that does not come from a protected ref; use `--trust-from <protected ref>`"
            ),
            flag,
        );
    }
    let values = trust_from_values(&call.args);
    // The worst value decides: any head ref, else any ref this scan cannot resolve.
    let worst = values
        .iter()
        .max_by_key(|v| match classify(v, cfg) {
            RefKind::Protected => 0,
            RefKind::Unknown => 1,
            RefKind::Head => 2,
        })
        .cloned();
    match worst {
        Some(value) => match classify(&value, cfg) {
            RefKind::Protected => Trust::Fine,
            RefKind::Head => Trust::Bad(
                format!(
                    "`{name} check --trust-from {value}` reads trust from the pull request head, which the pull request controls; name a protected ref such as the base branch"
                ),
                value,
            ),
            RefKind::Unknown => Trust::Unknown(
                format!(
                    "`{name} check --trust-from {value}` names a ref CI016 cannot show is protected: a branch name or an expression says nothing about branch protection; use `${{{{ github.event.pull_request.base.sha }}}}`, a commit id, or list the branch in the CI `protected_refs` setting"
                ),
                value,
            ),
        },
        None if call.args.iter().any(|a| a == "--skip-tools") => Trust::Fine,
        None if guarded => Trust::Unknown(
            format!(
                "`{name} check` has no `--trust-from`, but an `if:` gates it on the pull request origin or ref protection, which CI016 does not evaluate"
            ),
            "check".to_owned(),
        ),
        None => Trust::Bad(
            format!(
                "`{name} check` in a privileged workflow reads trust from the checked-out lock, which the pull request can edit; pass `--trust-from <protected ref>` (or `--skip-tools`)"
            ),
            "check".to_owned(),
        ),
    }
}

// frob:ticket 01M99NCPB19MXHEDHHJ7R9M0B6
/// Judge a guard atom: `(true when it holds, true when it fails)` as to "the run is not from an
/// untrusted pull request head".
fn guard_leaf(expr: &Expr) -> (bool, bool) {
    match expr {
        Expr::Ctx(parts) => {
            let path = parts.join(".");
            if path.ends_with("head.repo.fork") || path.ends_with("head_repository.fork") {
                (false, true)
            } else {
                (path == "github.ref_protected", false)
            }
        }
        Expr::Eq(lhs, rhs) => match (&**lhs, &**rhs) {
            (Expr::Ctx(left), Expr::Ctx(right)) => {
                let (left, right) = (left.join("."), right.join("."));
                let same_repo = |named: &str, repo: &str| {
                    named.ends_with("head.repo.full_name") && repo == "github.repository"
                };
                (same_repo(&left, &right) || same_repo(&right, &left), false)
            }
            _ => (false, false),
        },
        _ => (false, false),
    }
}

// frob:ticket 01M99NCPB19MXHEDHHJ7R9M0B6
/// True when the `if:` on `holder` is true only for a run that is not from a pull request head
/// (`head.repo.fork == false`, `github.ref_protected`, a same-repository comparison). An `if:`
/// that does not parse, or that another branch of `||` can satisfy, is not a guard.
fn has_guard(holder: &crate::yaml::Value) -> bool {
    key(holder, "if")
        .and_then(scalar)
        .and_then(|cond| expr::parse(&cond))
        .is_some_and(|e| e.when_true(&guard_leaf))
}

/// Findings of CI016 for one parsed workflow.
pub(crate) fn check(wf: &Workflow<'_>, cfg: &CiConfig, out: &mut Vec<Verdict>) {
    if !PRIVILEGED_TRIGGERS
        .iter()
        .any(|t| wf.triggers().contains(*t))
    {
        return;
    }
    for job in wf.jobs() {
        for (idx, step) in job.steps().into_iter().enumerate() {
            let Some(script) = run_of(step) else {
                continue;
            };
            let guarded = has_guard(step) || has_guard(job.value);
            let env = literal_env(&[wf.env(), job.env(), key(step, "env")]);
            let read = calls_in(script, &env, &PROGRAMS);
            let (found, open_heredoc) = (read.found, read.open_heredoc);
            if open_heredoc {
                let site = (wf.path, wf.within_job(job.id, "<<"));
                out.push(Verdict::unresolved(
                    CI016,
                    UnresolvedReason::ParseFailed,
                    site,
                    "a heredoc in this `run:` script never closes, so CI016 did not read the lines after it".to_owned(),
                    format!("{}:{}:{idx}:open-heredoc", wf.path, job.id),
                ));
            }
            for call in found {
                let anchor = format!("{}:{}:{idx}:{}", wf.path, job.id, call.name());
                match judge(&call, guarded, cfg) {
                    Trust::Fine => {}
                    Trust::Bad(msg, text) => {
                        tracing::debug!(path = wf.path, job = job.id, idx, "CI016 fires");
                        let site = (wf.path, wf.within_job(job.id, &text));
                        out.push(fire(CI016, Severity::Error, site, msg, anchor));
                    }
                    Trust::Unknown(msg, text) => {
                        tracing::debug!(path = wf.path, job = job.id, idx, "CI016 unresolved");
                        let site = (wf.path, wf.within_job(job.id, &text));
                        out.push(Verdict::unresolved(
                            CI016,
                            UnresolvedReason::DynamicUnresolvable,
                            site,
                            msg,
                            anchor,
                        ));
                    }
                }
            }
        }
    }
}
