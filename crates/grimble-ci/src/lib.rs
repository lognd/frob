//! The CI and DK rule families over GitHub Actions workflows and Dockerfiles (design:
//! `docs/design/grimble/rule-families.md` section 5).
//!
//! [`analyze`] reads the repository's files through [`CiInput`] and returns every verdict as a
//! [`Verdict`]; the product converts them to its own findings. Rules are declared with `#[rule]`
//! ([`rules`]) and staged, like the architecture rules.
//!
//! | Rule | Polarity | Fires |
//! |---|---|---|
//! | `CI001` | P+ | an external `uses:` not pinned to a 40-hex SHA (unless its owner allows tag pins) |
//! | `CI002` | P- | no top-level `permissions` and a job without its own |
//! | `CI003` | P+ | top-level `permissions` grant write |
//! | `CI004` | P- | push or pull request workflow with no `concurrency` |
//! | `CI005` | P- | a job with no `timeout-minutes`, or one above `max_timeout` |
//! | `CI006` | P+ | `pull_request_target` or `workflow_run` checks out the pull request head |
//! | `CI007` | P+ | an attacker-influenced expression spliced into a `run:` script |
//! | `CI008` | P+ | a registry publish on a trigger not limited to release tags |
//! | `CI009` | P+ | a long-lived token publish where trusted publishing exists |
//! | `CI010` | P+ | `actions/checkout` without `persist-credentials: false` where it matters |
//! | `CI011` | P- | `pull_request_target` without explicit read-only `permissions` |
//! | `CI012` | P0 | toolchain, MSRV, Dependabot, CODEOWNERS or the `frob` verbs run disagree with the repository |
//! | `CI013` | P+ | a job calls an external reusable workflow with `secrets: inherit` |
//! | `CI014` | P+ | a workflow breaks the Actions syntax (a missing `on`, `jobs`, `runs-on` or step body) |
//! | `CI015` | P+ | an external action is archived or runs on an end-of-life Node runtime |
//! | `CI016` | P+ | a privileged workflow runs frob, grimble or crunk with trust not from a protected ref |
//! | `CI017` | P+ | a SHA-pinned `uses:` whose trailing comment is missing, names no version or disagrees with another pin |
//! | `DK001` | P- | the final stage runs as root |
//! | `DK002` | P+ | a base image is not pinned by digest (opt-in: `require_digest`) |
//! | `DK003` | P+ | a base image has no tag or `latest` |
//! | `DK004` | P+ | a download piped into a shell |
//!
//! A file that does not parse, or is listed but cannot be read, is an Unresolved finding
//! (`parse-failed`, filed under `CI014` for a workflow and under each `DK` rule for a Dockerfile),
//! never a clean verdict and never one a `CI002` exception hides.
//!
//! # Known limits
//!
//! - `CI012` reads a YAML float matrix entry (`1.70`) as `1.7`; quote versions in matrices.
//! - `CI012` reads the `frob` verbs of `run:` scripts lexically against a static verb table (not the
//!   CLI definition, which sits in a higher layer): a verb behind an alias, a variable or an
//!   expression, inside a command substitution within quotes, or run through another program
//!   (`cargo run -p frob -- ..`) is not judged, and only the verb and its first subcommand are.
//! - `CI001`, `CI006`, `CI007`, `CI010`, `CI013` and `CI015` are lexical fallbacks of the bound
//!   zizmor rules, and `CI014` of actionlint; they read the workflow text only (no `uses:`
//!   resolution, no shell parsing), so `CI007` and `CI010` are Errors even where the match is a
//!   guess (a false positive is fixed in the workflow or excepted). `CI014` knows only a few structural errors (no runner-label or expression typing),
//!   and `CI015` only a small offline table of archived actions and end-of-life Node majors.
//! - `CI016` reads `run:` scripts lexically: a literal `--trust-from` ref is taken as protected
//!   (the workflow text cannot show branch protection), and a ref held in an expression or variable
//!   that is neither a base nor a head context, or a step guarded by an `if:` on `head.repo.fork`
//!   or `ref_protected`, is Unresolved.
//!   It reads through `sudo`, `env`, `timeout`, `nohup`, `xargs` and similar wrappers, `bash -c`,
//!   `cargo run -- ..` and `.exe` or backslash program paths, but not a script file (`./ci.sh`), an
//!   alias or a program held in a variable; an unclosed heredoc is Unresolved.

// frob:ticket 01M3Z7157776CWEKRPG8886VJ4
// frob:ticket 01M5F010QB00AR00D4HYVYYPWH
// frob:ticket 01M5F010Y998BXB67KPZ4T040N
// frob:ticket 01M5F010V5GV0B7KJ7M5QQG70Q

mod ci;
mod consistency;
mod dk;
mod docker;
mod expr;
mod finding;
mod gha;
pub mod host;
mod pincomment;
mod publish;
pub mod rules;
mod shell;
mod summary;
mod supply;
mod trust;
mod verbs;
mod workflow;
mod yaml;
mod yamltree;

use std::collections::BTreeMap;

pub use grimble_verdict::Verdict;
pub use summary::{WorkflowSummary, summarize_workflow, top_level_strings};
pub use verbs::VERBS;

/// The workflow rules that judge each parsed workflow (CI012 is joined separately).
const WORKFLOW_RULES: [&str; 17] = [
    supply::CI001,
    ci::CI002,
    ci::CI003,
    ci::CI004,
    ci::CI005,
    supply::CI006,
    supply::CI007,
    ci::CI008,
    ci::CI009,
    supply::CI010,
    ci::CI011,
    consistency::CI012,
    gha::CI013,
    gha::CI014,
    gha::CI015,
    trust::CI016,
    pincomment::CI017,
];

/// The rule an unparsable or unreadable workflow is reported under: `CI014`, the syntax rule, so
/// that excepting `CI002` (permissions) does not hide a workflow nobody could read.
const PARSE_RULE: &str = "CI014";

/// The Dockerfile rules.
const DOCKER_RULES: [&str; 4] = [dk::DK001, dk::DK002, dk::DK003, dk::DK004];

/// Knobs of the CI and DK rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CiConfig {
    /// A `timeout-minutes` above this fires `CI005` (default 60).
    pub max_timeout: u32,
    /// Action owners whose `uses:` may be pinned by tag instead of a commit SHA (`CI001`).
    pub allow_tag_pins_for: Vec<String>,
    /// Extra context paths (dotted, `*` matches one segment) `CI007` treats as attacker-controlled.
    pub contexts: Vec<String>,
    /// An external `FROM` without `@sha256:` fires `DK002` (default off; the rule is opt-in).
    pub require_digest: bool,
    /// URL hosts whose downloads may be piped into a shell (`DK004`).
    pub allow_pipe_hosts: Vec<String>,
    /// Branches the host protects (`main`), which `CI016` accepts as a `--trust-from` ref. The
    /// workflow text cannot show branch protection, so a branch is trusted only when listed here.
    pub protected_refs: Vec<String>,
}

impl Default for CiConfig {
    /// The shipped defaults.
    fn default() -> Self {
        Self {
            max_timeout: 60,
            allow_tag_pins_for: Vec::new(),
            contexts: Vec::new(),
            require_digest: false,
            allow_pipe_hosts: Vec::new(),
            protected_refs: Vec::new(),
        }
    }
}

/// Everything the CI pass reads.
pub struct CiInput<'a> {
    /// Every repo-relative file path of the walk.
    pub files: &'a [String],
    /// The text of a repo-relative file, `None` when unreadable.
    pub read: &'a dyn Fn(&str) -> Option<String>,
    /// The rule knobs.
    pub config: &'a CiConfig,
}

/// What the CI pass found and examined.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct CiReport {
    /// Findings, sorted by file, rule and anchor.
    pub findings: Vec<Verdict>,
    /// Subjects examined per rule (workflows, jobs, Dockerfiles); a rule with no scope has none.
    pub subjects: BTreeMap<&'static str, usize>,
    /// Rules whose whole scope is absent here (rule id to the reason), so zero subjects is not a gap.
    pub not_applicable: BTreeMap<&'static str, String>,
}

/// The files of one kind: those read, and those the walk listed but could not read.
#[derive(Default)]
struct Texts<'a> {
    /// Path and text of each readable file.
    read: Vec<(&'a str, String)>,
    /// Paths that were listed but unreadable (each is an Unresolved finding, never a skip).
    unreadable: Vec<&'a str>,
}

/// Run the CI and DK rules over `input`.
pub fn analyze(input: &CiInput<'_>) -> CiReport {
    let mut report = CiReport::default();
    let texts = |pred: fn(&str) -> bool| -> Texts<'_> {
        let mut found = Texts::default();
        for f in input.files.iter().filter(|f| pred(f)) {
            if let Some(t) = (input.read)(f) {
                found.read.push((f.as_str(), t));
            } else {
                tracing::warn!(file = f.as_str(), "unreadable file is Unresolved");
                found.unreadable.push(f.as_str());
            }
        }
        found
    };
    let workflows = texts(gob_symbols::is_workflow_path);
    let dockerfiles = texts(gob_symbols::is_dockerfile_path);
    workflow_pass(input, &workflows, &mut report);
    docker_pass(input.config, &dockerfiles, &mut report);
    report
        .findings
        .sort_by(|a, b| (&a.file, a.rule, &a.anchor).cmp(&(&b.file, b.rule, &b.anchor)));
    tracing::info!(findings = report.findings.len(), subjects = ?report.subjects, "CI pass done");
    report
}

/// Parse each workflow and run the per-workflow rules; returns the parsed workflows and the subject counts.
fn check_workflows<'a>(
    cfg: &CiConfig,
    files: &'a [(&str, String)],
    report: &mut CiReport,
) -> (Vec<workflow::Workflow<'a>>, ci::Subjects) {
    let mut parsed = Vec::new();
    let mut subjects = ci::Subjects::default();
    for (path, text) in files {
        match workflow::Workflow::parse(path, text) {
            Ok(wf) => {
                report.findings.extend(ci::check(&wf, cfg, &mut subjects));
                supply::check(&wf, cfg, &mut report.findings);
                gha::check(&wf, &mut report.findings);
                trust::check(&wf, cfg, &mut report.findings);
                parsed.push(wf);
            }
            Err(why) => {
                tracing::warn!(path, why, "workflow does not parse");
                report
                    .findings
                    .push(finding::parse_failed(PARSE_RULE, path, &why));
            }
        }
    }
    (parsed, subjects)
}

/// Run the workflow rules and CI012.
fn workflow_pass(input: &CiInput<'_>, texts: &Texts<'_>, report: &mut CiReport) {
    let files = texts.read.as_slice();
    for path in &texts.unreadable {
        report.findings.push(finding::unreadable(PARSE_RULE, path));
    }
    if files.is_empty() && texts.unreadable.is_empty() {
        tracing::debug!("no workflows in the walk; CI rules do not apply");
        for id in WORKFLOW_RULES {
            report
                .not_applicable
                .insert(id, "no GitHub Actions workflows in the walk".to_owned());
        }
        return;
    }
    if files.is_empty() {
        for id in WORKFLOW_RULES {
            report.subjects.insert(id, texts.unreadable.len());
        }
        return;
    }
    let (parsed, subjects) = check_workflows(input.config, files, report);
    let repo = consistency::Repo {
        files: input.files,
        read: input.read,
    };
    report.findings.extend(consistency::check(&repo, &parsed));
    report.findings.extend(pincomment::check(&parsed));
    for id in WORKFLOW_RULES {
        report.subjects.insert(id, files.len());
    }
    report.subjects.insert(ci::CI005, subjects.jobs);
}

/// Run the Dockerfile rules.
fn docker_pass(cfg: &CiConfig, texts: &Texts<'_>, report: &mut CiReport) {
    let files = texts.read.as_slice();
    for path in &texts.unreadable {
        for id in DOCKER_RULES {
            report.findings.push(finding::unreadable(id, path));
        }
    }
    if files.is_empty() && texts.unreadable.is_empty() {
        tracing::debug!("no Dockerfiles in the walk; DK rules do not apply");
        for id in DOCKER_RULES {
            report
                .not_applicable
                .insert(id, "no Dockerfiles in the walk".to_owned());
        }
        return;
    }
    for (path, text) in files {
        report.findings.extend(dk::check(path, text, cfg));
    }
    for id in DOCKER_RULES {
        report
            .subjects
            .insert(id, files.len() + texts.unreadable.len());
    }
}
