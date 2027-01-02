//! `[[check.tool]]` stages: external commands run after the built-in rules.
//!
//! A stage with a `parser` also turns the tool's JSON output into findings
//! with real spans and CI ids; a stage whose tool version is outside its
//! configured range yields one non-required Unresolved finding instead.

use std::collections::HashMap;
use std::path::Path;
use std::time::{Duration, Instant};

use gob_exec::{
    ExecError, Limits, Outcome, Output, ProcessPack, Program, Runner, Spec, resolve_pack,
};
use gob_rules::{Finding, RequiredReason, Rule, RuleId, Severity};
use gob_text::{FileInterner, LineCol, LineIndex, Span, TextRange, TextSize};
use gob_walk::{Dialect, PatternSet};

use crate::config::{FILE_TOKEN, ToolParser, ToolStage};
use crate::packages::Affected;
use crate::prereq::Prereqs;
use crate::report::Timing;
use crate::rules::Tool001;
use crate::tool_parse::{
    RawFinding, RawRange, VersionVerdict, check_version, classify, default_version_args,
    find_version, parse,
};
use crate::version_bump::Gate;

/// A store of finished tool-stage results keyed by the hash of everything the stage reads.
///
/// Payloads are opaque to the store. A failed `store` only costs a later re-run, so it reports nothing.
pub trait ToolMemo: std::fmt::Debug + Send + Sync {
    /// The payload recorded under `key`, if any.
    fn load(&self, key: &str) -> Option<String>;
    /// Record `payload` under `key`.
    fn store(&self, key: &str, payload: &str);
}

/// Decides whether a resolved tool program may run (docs/design/shared/security.md section 2.4, I11).
///
/// The implementor owns the trust store or base-ref lookup; this crate only asks. `stage` is the stage as
/// declared in `frob.toml` (a prerequisite or fix command of a stage is asked about under that stage), so
/// an implementor can trust a declaration, a binary, or both.
pub trait ToolTrust: std::fmt::Debug + Send + Sync {
    /// True when `stage` may run the binary at `pack.path` with `pack.digest` in this repository.
    fn is_trusted(&self, stage: &ToolStage, pack: &ProcessPack) -> bool;
    /// What a user does to trust `stage`, as a sentence fragment naming the exact command; shown in the untrusted finding.
    fn trust_command(&self, stage: &ToolStage, pack: &ProcessPack) -> String;
}

/// Bumped when the key recipe or the payload shape changes, so old records never match.
const MEMO_VERSION: &str = "tool-memo-v1";

/// Feed one tagged, length-prefixed field to `h` so adjacent values cannot run together.
fn field(h: &mut blake3::Hasher, tag: &str, value: &[u8]) {
    h.update(tag.as_bytes());
    h.update(&(value.len() as u64).to_le_bytes());
    h.update(value);
}

/// Files that are implicit inputs of every stage: its configuration (frob:ticket 01M4HKDJDC1ZMQRHY83TFM9EYJ).
const IMPLICIT_INPUTS: &[&str] = &["frob.toml"];

/// The glob set of the stage's declared `inputs`; `None` when a glob is invalid.
fn input_globs(stage: &ToolStage) -> Option<PatternSet> {
    PatternSet::new(&stage.inputs, Dialect::Plain).ok()
}

/// Folds what identifies the stage's command, parser, arguments and version range into `h`.
fn hash_stage_identity(h: &mut blake3::Hasher, stage: &ToolStage) {
    field(h, "v", MEMO_VERSION.as_bytes());
    field(h, "command", stage.command.as_bytes());
    field(h, "parser", format!("{:?}", stage.parser).as_bytes());
    for a in &stage.args {
        field(h, "arg", a.as_bytes());
    }
    for a in stage.version_args.iter().flatten() {
        field(h, "varg", a.as_bytes());
    }
    field(
        h,
        "min",
        stage.min_version.as_deref().unwrap_or("").as_bytes(),
    );
    field(
        h,
        "max",
        stage.max_version.as_deref().unwrap_or("").as_bytes(),
    );
}

// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
/// The memo key of `stage`: its command line and version window plus the content of every file its `inputs` match.
///
/// `None` when the stage declares no inputs (what it reads is unknown) or a glob does not parse.
/// No process is spawned: the key is a pure function of the stage and the file digests.
///
/// Files under a directory in `excluded` (a workspace package outside the stage's cone) are left
/// out, so a change there keeps the key; `frob.toml` and every file outside those directories stay in
/// (frob:ticket 01M6812DDVSJ26J6SH1FGKJCXP).
fn memo_key(
    stage: &ToolStage,
    files: &[gob_walk::FileEntry],
    excluded: &[String],
) -> Option<String> {
    if stage.inputs.is_empty() {
        return None;
    }
    let set = input_globs(stage)?;
    let mut h = blake3::Hasher::new();
    hash_stage_identity(&mut h, stage);
    hash_input_files(&mut h, files, &set, excluded);
    Some(h.finalize().to_hex().to_string())
}

// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
/// Feeds `h` the path and digest of every file the stage reads: the implicit inputs and each match of `set` outside `excluded`.
fn hash_input_files(
    h: &mut blake3::Hasher,
    files: &[gob_walk::FileEntry],
    set: &PatternSet,
    excluded: &[String],
) {
    let outside = |path: &str| {
        excluded.iter().any(|d| {
            path.strip_prefix(d.as_str())
                .is_some_and(|r| r.starts_with('/'))
        })
    };
    for f in files.iter().filter(|f| {
        IMPLICIT_INPUTS.contains(&f.path.as_str()) || (set.is_match(&f.path) && !outside(&f.path))
    }) {
        field(h, "file", f.path.as_bytes());
        field(h, "digest", f.digest.as_bytes());
    }
}

/// Trailing characters of a tool's output quoted in the finding.
const TAIL: usize = 400;

fn tail(text: &str) -> String {
    let t = text.trim();
    let skip = t.chars().count().saturating_sub(TAIL);
    t.chars().skip(skip).collect()
}

/// Escape `text` for one line of a finding: control characters become visible escapes.
pub(crate) fn escape(text: &str) -> String {
    text.chars()
        .flat_map(|c| {
            if c.is_control() {
                c.escape_default().collect::<Vec<_>>()
            } else {
                vec![c]
            }
        })
        .collect()
}

// frob:ticket 01M4GKCBT6MW3BHED91718ANQ7
/// True when a stderr line looks like the tool reporting a failure rather than progress.
fn error_looking(line: &str) -> bool {
    let l = line.to_ascii_lowercase();
    ["error", "fatal", "panic", "failed", "cannot", "no such"]
        .iter()
        .any(|k| l.contains(k))
}

// frob:ticket 01M4GKCBT6MW3BHED91718ANQ7
/// The escaped, capped excerpt of a stream, or `(empty)`.
///
/// Output that fits the cap is quoted whole. Longer output shows the last two
/// error-looking lines and the last two lines, so leading INFO noise is dropped.
pub(crate) fn excerpt(text: &str) -> String {
    let t = text.trim();
    if t.is_empty() {
        return "(empty)".to_owned();
    }
    if t.chars().count() <= TAIL {
        return escape(t);
    }
    let lines: Vec<&str> = t.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    let mut keep: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, l)| error_looking(l))
        .map(|(i, _)| i)
        .rev()
        .take(2)
        .collect();
    keep.extend(lines.len().saturating_sub(2)..lines.len());
    keep.sort_unstable();
    keep.dedup();
    let picked: Vec<String> = keep
        .iter()
        .map(|&i| {
            let l = lines[i];
            if l.chars().count() > 90 {
                format!("{}...", l.chars().take(90).collect::<String>())
            } else {
                l.to_owned()
            }
        })
        .collect();
    escape(&tail(&picked.join(" | ")))
}

/// The command line of a stage invocation, for a finding.
fn command_line(stage: &ToolStage, args: &[String]) -> String {
    escape(
        &std::iter::once(stage.command.as_str())
            .chain(args.iter().map(String::as_str))
            .collect::<Vec<_>>()
            .join(" "),
    )
}

/// The status of a finished run, for a finding.
pub(crate) fn status_text(o: &Output) -> String {
    match o.status {
        Outcome::Exited(code) => format!("exit {code}"),
        Outcome::Signaled => "terminated by a signal".to_owned(),
        Outcome::TimedOut => "timed out".to_owned(),
    }
}

/// The message of a `tool-failed` finding: stage, command, status and stderr excerpt.
fn failure(stage: &ToolStage, args: &[String], what: &str, status: &str, stderr: &str) -> String {
    format!(
        "tool stage `{}` {what}: command `{}`; status: {status}; stderr: {}",
        stage.name,
        command_line(stage, args),
        excerpt(stderr)
    )
}

// frob:ticket 01M9GMGW508PK9ZTA75PP5ST4S
/// What to do when the program of a required `stage` is not installed: install it, or take the stage out of the gate.
fn missing_remedy(stage: &ToolStage) -> String {
    let install = if matches!(stage.command.as_str(), "uv" | "uvx") {
        "install uv (https://docs.astral.sh/uv/) so `uvx` is on PATH".to_owned()
    } else {
        format!("install `{}` and put it on PATH", stage.command)
    };
    format!(
        "{install}, or point the stage's `command` at an installed tool, or set `optional = true` on `[[check.tool]] name = \"{}\"` in frob.toml, or remove the stage",
        stage.name
    )
}

/// A frob finding produced from a tool result, with the tool's own id kept beside the mapped rule id.
#[derive(Debug, Clone)]
pub(crate) struct ToolFinding {
    /// The finding as the pipeline treats it.
    pub finding: Finding,
    /// The tool's own id (`source_rule`); `None` for a `TOOL001` about the stage itself.
    pub source_rule: Option<String>,
}

/// A result the tool itself suppressed (`# noqa`, `eslint-disable`, `#pragma warning disable`): input of EXC017.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ToolSuppression {
    /// Stage that ran the tool.
    pub stage: String,
    /// The tool's own id.
    pub source_rule: String,
    /// The frob rule the id maps to (`TOOL002` when unmapped).
    pub rule: RuleId,
    /// Repo-relative path the suppression applies to.
    pub path: String,
    /// SARIF suppression kind (`inSource` or `external`).
    pub kind: String,
    /// The author's justification, possibly empty.
    pub justification: String,
}

/// Everything the tool stages produced.
#[derive(Debug, Default)]
pub(crate) struct ToolOutput {
    /// Findings (and stage failures) in stage order.
    pub findings: Vec<ToolFinding>,
    /// Natively suppressed results, which are not findings.
    pub suppressed: Vec<ToolSuppression>,
}

/// What running one stage produced.
enum StageResult {
    /// The binary was not found.
    Missing(String),
    /// The program is not trusted (or resolves inside the work tree); the stage did not run.
    Untrusted(String),
    /// The tool did not produce evidence (unresolvable, abnormal exit, unreadable output); carries the full message.
    Failed(String),
    /// The stage failed for another reason.
    Problem(String),
    /// The tool's version is outside the configured range.
    Lag(String),
    /// The stage ran; these are the tool's parsed findings, not yet located (empty without a parser).
    Done(Vec<RawFinding>),
}

fn spec(root: &Path, stage: &ToolStage, args: Vec<String>) -> Spec {
    Spec {
        program: Program::for_command(&stage.command),
        args,
        cwd: Some(root.to_path_buf()),
        env: Vec::new(),
        timeout: Duration::from_secs(stage.timeout_secs),
        capture: true,
    }
}

/// Run `stage` with `args`: through the verified `pack` when there is one, else by name.
pub(crate) fn launch(
    runner: &Runner,
    root: &Path,
    stage: &ToolStage,
    pack: Option<&ProcessPack>,
    args: Vec<String>,
) -> Result<Output, ExecError> {
    match pack {
        Some(pack) => runner.run_pack(
            pack,
            args,
            Some(root.to_path_buf()),
            Duration::from_secs(stage.timeout_secs),
        ),
        None => runner.run(&spec(root, stage, args)),
    }
}

/// Resolve and vet the stage's program under `trust`; `Err` is the stage result that replaces the run.
///
/// Refuses a program inside the work tree, and an unknown digest is Unresolved untrusted with the
/// trust command. `None` trust is the unenforced legacy path (a caller that has no trust source).
fn vet(
    root: &Path,
    stage: &ToolStage,
    declared: &ToolStage,
    trust: Option<&dyn ToolTrust>,
) -> Result<Option<ProcessPack>, StageResult> {
    let search = std::env::var_os("PATH").unwrap_or_default();
    vet_on(root, stage, declared, trust, &search)
}

/// [`vet`] against an explicit `PATH` list.
fn vet_on(
    root: &Path,
    stage: &ToolStage,
    declared: &ToolStage,
    trust: Option<&dyn ToolTrust>,
    search: &std::ffi::OsStr,
) -> Result<Option<ProcessPack>, StageResult> {
    let Some(trust) = trust else {
        return Ok(None);
    };
    match resolve_pack(&stage.command, root, search) {
        Ok(pack) if trust.is_trusted(declared, &pack) => {
            tracing::debug!(stage = %stage.name, path = %pack.path.display(), "tool program trusted");
            Ok(Some(pack))
        }
        Ok(pack) => {
            tracing::warn!(stage = %stage.name, path = %pack.path.display(), digest = %pack.digest, "tool program untrusted; not run");
            Err(StageResult::Untrusted(format!(
                "tool stage `{}` ({}) is untrusted: {} {} was not run; {}",
                stage.name,
                stage.command,
                pack.path.display(),
                pack.digest,
                trust.trust_command(declared, &pack)
            )))
        }
        Err(err @ ExecError::NotFound { .. }) => {
            Err(StageResult::Missing(format!("could not run: {err}")))
        }
        Err(err) => {
            tracing::warn!(stage = %stage.name, %err, "tool program refused");
            Err(StageResult::Untrusted(format!(
                "tool stage `{}` ({}) was refused and not run: {err}",
                stage.name, stage.command
            )))
        }
    }
}

/// Repo-relative, forward-slash form of a path a tool printed.
fn normalize(root: &Path, printed: &str) -> String {
    let unified = printed.replace('\\', "/");
    let root_text = gob_path::forward_slashes(root);
    let rel = unified
        .strip_prefix(root_text.trim_end_matches('/'))
        .map_or(unified.as_str(), |r| r.trim_start_matches('/'));
    rel.trim_start_matches("./").to_owned()
}

/// Per-stage cache of line indexes, so a file is read once.
#[derive(Default)]
struct Indexes(HashMap<String, Option<(String, LineIndex)>>);

impl Indexes {
    /// The range from `start` to `end` (line, character column; end exclusive), or `None` when the file is unreadable.
    fn char_range(
        &mut self,
        root: &Path,
        path: &str,
        start: (u32, u32),
        end: (u32, u32),
    ) -> Option<TextRange> {
        let slot = self.slot(root, path);
        let (text, index) = slot?;
        let from = char_offset(text, index, start.0, start.1)?;
        let to = char_offset(text, index, end.0, end.1)
            .filter(|t| *t >= from)
            .unwrap_or(from);
        Some(TextRange::new(from, to))
    }

    /// The file's walked (git-normalized) text and index: the basis of every offset a finding carries.
    ///
    /// A tool's line and column are the same in the raw CRLF text, and a file outside the walk reads raw.
    fn slot(&mut self, root: &Path, path: &str) -> Option<&(String, LineIndex)> {
        self.0
            .entry(path.to_owned())
            .or_insert_with(|| {
                let bytes = gob_walk::read_normalized(root, path).ok()?;
                let text = String::from_utf8(bytes).ok()?;
                let index = LineIndex::new(&text).ok()?;
                Some((text, index))
            })
            .as_ref()
    }

    fn line_range(
        &mut self,
        root: &Path,
        path: &str,
        line: u32,
        col: u32,
        end: u32,
    ) -> Option<TextRange> {
        let slot = self.slot(root, path);
        let (_, index) = slot?;
        let start = index.offset(LineCol { line, col })?;
        let stop = index
            .offset(LineCol { line, col: end })
            .filter(|s| *s >= start)
            .unwrap_or(start);
        Some(TextRange::new(start, stop))
    }
}

/// The byte offset of 1-based character column `col` on `line`, clamped to the line's end.
fn char_offset(text: &str, index: &LineIndex, line: u32, col: u32) -> Option<TextSize> {
    let start = index.offset(LineCol { line, col: 1 })?;
    let rest = &text[start.to_usize()..];
    let line_text = rest.split('\n').next().unwrap_or_default();
    let skip = usize::try_from(col.saturating_sub(1)).unwrap_or(usize::MAX);
    let bytes = line_text
        .char_indices()
        .nth(skip)
        .map_or(line_text.len(), |(i, _)| i);
    Some(TextSize::new(u32::try_from(start.to_usize() + bytes).ok()?))
}

/// The span of `raw` in the repository, or `None` when the tool gave no usable location.
fn locate(
    root: &Path,
    files: &mut FileInterner,
    indexes: &mut Indexes,
    path: &str,
    raw: &RawRange,
) -> Option<Span> {
    if path.is_empty() {
        return None;
    }
    let range = match *raw {
        RawRange::None => return None,
        RawRange::Bytes { start, end } => {
            TextRange::new(TextSize::new(start), TextSize::new(end.max(start)))
        }
        RawRange::LineCol { line, col, end_col } => {
            indexes.line_range(root, path, line, col, end_col)?
        }
        RawRange::CharRange {
            line,
            col,
            end_line,
            end_col,
        } => indexes.char_range(root, path, (line, col), (end_line, end_col))?,
    };
    Some(Span::new(files.intern(path), range))
}

/// Turn the parsed findings of `stage` into frob findings (dropped ones omitted; suppressed ones set aside).
fn to_findings(
    root: &Path,
    stage: &ToolStage,
    raws: &[RawFinding],
    files: &mut FileInterner,
) -> ToolOutput {
    let mut indexes = Indexes::default();
    let mut run = ToolOutput::default();
    for raw in raws {
        let Some((rule, severity)) = classify(stage, raw) else {
            continue;
        };
        let path = normalize(root, &raw.path);
        if let Some(s) = &raw.suppressed {
            tracing::debug!(stage = %stage.name, tool_id = %raw.tool_id, rule = %rule, path = %path, kind = %s.kind, "tool result suppressed natively");
            run.suppressed.push(ToolSuppression {
                stage: stage.name.clone(),
                source_rule: raw.tool_id.clone(),
                rule,
                path,
                kind: s.kind.clone(),
                justification: s.justification.clone(),
            });
            continue;
        }
        let span = locate(root, files, &mut indexes, &path, &raw.range);
        let message = format!("{}/{}: {}", stage.name, raw.tool_id, raw.message);
        tracing::debug!(stage = %stage.name, tool_id = %raw.tool_id, rule = %rule, path = %path, located = span.is_some(), "tool finding");
        run.findings.push(ToolFinding {
            finding: Finding::new(rule, severity, span, message, &path),
            source_rule: Some(raw.tool_id.clone()),
        });
    }
    run
}

/// The tool's version text, or `Err` with the stage result when the probe fails.
fn tool_version(
    runner: &Runner,
    root: &Path,
    stage: &ToolStage,
    pack: Option<&ProcessPack>,
) -> Result<Option<String>, StageResult> {
    let Some(args) = stage
        .version_args
        .clone()
        .or_else(|| default_version_args(stage.parser))
    else {
        return Ok(None);
    };
    match launch(runner, root, stage, pack, args.clone()) {
        Ok(o) if o.status == Outcome::Exited(0) => {
            Ok(find_version(&format!("{}\n{}", o.stdout, o.stderr)))
        }
        Ok(o) => Err(StageResult::Failed(failure(
            stage,
            &args,
            "version probe failed",
            &status_text(&o),
            &o.stderr,
        ))),
        Err(err @ ExecError::NotFound { .. }) => {
            Err(StageResult::Missing(format!("could not run: {err}")))
        }
        Err(err) => Err(StageResult::Failed(failure(
            stage,
            &args,
            &format!("version probe could not run ({err})"),
            "not run",
            "",
        ))),
    }
}

/// Exit codes a parsed tool uses to report findings rather than failure.
fn normal_exits(parser: ToolParser) -> &'static [i32] {
    match parser {
        ToolParser::None => &[0],
        ToolParser::ZizmorJsonV1 => &[0, 10, 11, 12, 13, 14],
        // frob:ticket 01M4D90ZDHTSR1JX06Z17FNR3C
        // ruff exits 1 when it reports violations and 2 on abnormal termination.
        ToolParser::ActionlintJson
        | ToolParser::Sarif
        | ToolParser::RuffJson
        | ToolParser::TyGitlab
        | ToolParser::PyrightJson
        | ToolParser::EslintJson
        | ToolParser::FormatterList
        | ToolParser::SemverChecksText
        | ToolParser::GriffeText
        | ToolParser::ApiExtractorText
        | ToolParser::RoslynSarif => &[0, 1],
        // frob:ticket 01M4CXSY224VNMR2R5Q69D9E89
        // tsc exits 1 on diagnostics with emit skipped and 2 on diagnostics with emit generated.
        ToolParser::TscText => &[0, 1, 2],
        // Lints under `-D warnings` and compile errors both exit 101; the diagnostics decide.
        ToolParser::CargoJson => &[0, 101],
        // frob:ticket 01M4D95VS2KPK91REEZ8KA74BB
        // frob:ticket 01M4D92HMPWHFY5WGGY3KGFTNE
        // typos exits 2 when it reports typos.
        ToolParser::StylelintJson | ToolParser::TyposJson => &[0, 2],
    }
}

/// Describe a run that did not finish normally; `None` for a normal exit.
// frob:ticket 01M97H3TN15TBGJPPDZH3C327C
fn abnormal(o: &Output, stage: &ToolStage) -> Option<String> {
    match o.status {
        Outcome::Exited(0) => None,
        Outcome::Exited(code) => {
            let shown = tail(&format!("{}\n{}", o.stdout, o.stderr));
            Some(if shown.is_empty() {
                format!(
                    "exited {code}: it printed nothing; run `{}` by hand to see why",
                    command_line(stage, &stage.args)
                )
            } else {
                format!("exited {code}: {shown}")
            })
        }
        Outcome::Signaled => Some("was terminated by a signal".to_owned()),
        Outcome::TimedOut => Some(format!("timed out after {}s", stage.timeout_secs)),
    }
}

/// Exit statuses of `stage` that are not a tool error: its definition's classes, else the parser's.
fn stage_normal_exits(stage: &ToolStage) -> Vec<i32> {
    stage
        .def
        .as_deref()
        .and_then(crate::tool_def::lookup)
        .map(crate::tool_def::ToolDef::normal_exits)
        .filter(|e| !e.is_empty())
        .unwrap_or_else(|| normal_exits(stage.parser).to_vec())
}

/// `stage` with the definition's argv variant for the probed `version`, when its `def` has one that matches.
///
/// Only a stage still on the definition's default argv is swapped; an explicit `args` always wins.
fn with_variant(stage: &ToolStage, version: Option<&str>) -> ToolStage {
    let Some(def) = stage.def.as_deref().and_then(crate::tool_def::lookup) else {
        return stage.clone();
    };
    let mut out = stage.clone();
    if stage.args == def.default_args() {
        out.args = def.args_for(version);
    }
    out
}

// frob:ticket 01M4D94J5J2TZEXTB8GH36992B
// frob:ticket 01M4D94PD6M68GJ6MEDBVDP7MK
/// The text a parser reads: formatters, cargo-semver-checks, griffe and api-extractor report on stderr too.
fn report_text(stage: &ToolStage, output: &gob_exec::Output) -> String {
    let both = matches!(
        stage.parser,
        ToolParser::FormatterList
            | ToolParser::SemverChecksText
            | ToolParser::GriffeText
            | ToolParser::ApiExtractorText
    );
    if both {
        format!("{}\n{}", output.stdout, output.stderr)
    } else {
        output.stdout.clone()
    }
}

/// True for a `uv run` stage that uses the project environment (no `--no-project`, `--isolated`, `--script`).
fn is_project_uv_run(stage: &ToolStage) -> bool {
    if stage.command != "uv" || std::env::var_os("UV_PROJECT_ENVIRONMENT").is_some() {
        return false;
    }
    let mut words = stage.args.iter().filter(|a| !a.starts_with('-'));
    if words.next().map(String::as_str) != Some("run") {
        return false;
    }
    let opts_out = ["--no-project", "--isolated", "--script"];
    !stage.args.iter().any(|a| opts_out.contains(&a.as_str()))
}

/// The `uv sync` line a uv-run `stage` needs before it can run in `root`, when the checkout has no `.venv`.
///
/// `None` unless the stage runs `uv run` against a project (a `pyproject.toml` in `root`, no
/// `--no-project`/`--isolated`/`--script`), the checkout has no virtual environment yet, and the
/// environment location is not redirected by `UV_PROJECT_ENVIRONMENT`. It is `uv sync --frozen`
/// when a lockfile exists so the sync never rewrites it, else `uv sync`.
// frob:ticket 01M5MMEYZXZW5MNXSTMZ9F7SRN
#[must_use]
pub(crate) fn uv_sync_line(root: &Path, stage: &ToolStage) -> Option<String> {
    if !is_project_uv_run(stage) {
        return None;
    }
    if !root.join("pyproject.toml").is_file() || root.join(".venv").join("pyvenv.cfg").is_file() {
        return None;
    }
    Some(if root.join("uv.lock").is_file() {
        "uv sync --frozen".to_owned()
    } else {
        "uv sync".to_owned()
    })
}

/// Run the prerequisites `stage` needs, syncing a missing uv environment first; `Err` is the Unresolved message.
// frob:ticket 01M5MMEYZXZW5MNXSTMZ9F7SRN
fn ensure_prereqs(
    runner: &Runner,
    root: &Path,
    stage: &ToolStage,
    trust: Option<&dyn ToolTrust>,
    prereqs: &Prereqs,
) -> Result<(), String> {
    let Some(line) = uv_sync_line(root, stage) else {
        return prereqs.ensure(runner, root, stage, trust, None);
    };
    tracing::info!(stage = %stage.name, line, "uv environment missing; syncing first");
    prereqs.ensure(runner, root, stage, trust, Some(&line))
}

/// Rustc error codes and phrases that a stale artifact in a shared target dir produces for code that compiles.
const STALE_CODES: &[&str] = &["E0432", "E0433", "E0425", "E0412"];
const STALE_PHRASES: &[&str] = &["unresolved import", "cannot find", "failed to resolve"];

/// Whether `text` carries the unresolved-item compile-error signature of a stale shared-target artifact.
fn stale_signature(text: &str) -> bool {
    STALE_CODES.iter().any(|c| text.contains(c)) || STALE_PHRASES.iter().any(|p| text.contains(p))
}

/// The package names cargo reports as "could not compile `name`" in `text`, deduplicated in order.
fn failed_crates(text: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for rest in text.split("could not compile `").skip(1) {
        if let Some(name) = rest.split('`').next()
            && !name.is_empty()
            && !names.iter().any(|n| n == name)
        {
            names.push(name.to_owned());
        }
    }
    names
}

/// The hint a finding carries when a rerun did not clear a stale-signature compile failure.
fn stale_hint(crates: &[String]) -> String {
    let clean = if crates.is_empty() {
        "cargo clean -p <crate>".to_owned()
    } else {
        crates
            .iter()
            .map(|c| format!("cargo clean -p {c}"))
            .collect::<Vec<_>>()
            .join("; ")
    };
    format!(
        "(hint: unresolved-item errors can come from a stale artifact in a CARGO_TARGET_DIR shared by several worktrees; try `{clean}`)"
    )
}

/// The `cargo clean -p <krate>` argument list for a cargo stage, keeping an `env VAR=x cargo` wrapper's prefix.
fn clean_args(stage: &ToolStage, krate: &str) -> Option<Vec<String>> {
    let tail = ["clean", "-p", krate].map(str::to_owned);
    if stage.command == "cargo" {
        return Some(tail.to_vec());
    }
    if stage.command == "env" {
        let at = stage.args.iter().position(|a| a == "cargo")?;
        let mut args = stage.args[..=at].to_vec();
        args.extend(tail);
        return Some(args);
    }
    None
}

/// Whether `stage` invokes cargo directly or through an `env` wrapper.
fn is_cargo_stage(stage: &ToolStage) -> bool {
    stage.command == "cargo" || (stage.command == "env" && stage.args.iter().any(|a| a == "cargo"))
}

/// How a stale-artifact check ended for one stage run.
#[derive(Debug, PartialEq, Eq)]
enum Stale {
    /// No stale signature, or the rerun cleared it.
    Clear,
    /// The failure still carries the signature after one rerun; the hint names the packages to clean.
    Persists(Vec<String>),
}

/// Rerun a failed compile at most once when its output has the stale-artifact signature.
///
/// `clean` is told the failed package names before the single `rerun`; a rerun that still shows the
/// signature yields [`Stale::Persists`] so the caller can add the hint to its finding.
fn retry_stale(
    stage_name: &str,
    first: Output,
    clean: impl FnOnce(&[String]),
    rerun: impl FnOnce() -> Result<Output, ExecError>,
) -> (Result<Output, ExecError>, Stale) {
    let text = |o: &Output| format!("{}\n{}", o.stdout_raw, o.stderr);
    if first.status == Outcome::Exited(0) || !stale_signature(&text(&first)) {
        return (Ok(first), Stale::Clear);
    }
    let crates = failed_crates(&text(&first));
    tracing::warn!(stage = %stage_name, ?crates, "unresolved-item compile errors; cleaning and rerunning once");
    clean(&crates);
    match rerun() {
        Ok(second) if !stale_signature(&text(&second)) || second.status == Outcome::Exited(0) => {
            tracing::warn!(stage = %stage_name, "stale-artifact signature cleared by the rerun");
            (Ok(second), Stale::Clear)
        }
        Ok(second) => {
            let again = failed_crates(&text(&second));
            let crates = if again.is_empty() { crates } else { again };
            tracing::warn!(stage = %stage_name, ?crates, "stale-artifact signature persists after the rerun");
            (Ok(second), Stale::Persists(crates))
        }
        Err(err) => {
            tracing::error!(stage = %stage_name, %err, "stale-artifact rerun could not run");
            (Err(err), Stale::Clear)
        }
    }
}

/// Append the stale-artifact `hint` to a stage result's message(s).
fn hinted(result: StageResult, hint: &str) -> StageResult {
    match result {
        StageResult::Failed(m) => StageResult::Failed(format!("{m} {hint}")),
        StageResult::Problem(m) => StageResult::Problem(format!("{m} {hint}")),
        StageResult::Done(mut raws) => {
            for raw in &mut raws {
                if stale_signature(&raw.message) || stale_signature(&raw.tool_id) {
                    raw.message = format!("{} {hint}", raw.message);
                }
            }
            StageResult::Done(raws)
        }
        other => other,
    }
}

/// The exit status `goway run` uses when no helper could run the command (pool unreachable or full).
const GOWAY_UNAVAILABLE: i32 = 125;

/// The `goway run` argument list that runs `stage`'s command line on a helper.
fn goway_args(stage: &ToolStage) -> Vec<String> {
    ["run", "--with-git", "--"]
        .into_iter()
        .map(str::to_owned)
        .chain(std::iter::once(stage.command.clone()))
        .chain(stage.args.iter().cloned())
        .collect()
}

/// True when an offloaded run produced a verdict worth keeping: it ran, was not the "no helper" exit,
/// and (for a parsed stage) printed output its parser reads.
fn offload_usable(stage: &ToolStage, output: &Output) -> bool {
    match output.status {
        Outcome::Exited(GOWAY_UNAVAILABLE) | Outcome::Signaled | Outcome::TimedOut => false,
        Outcome::Exited(_) if stage.parser == ToolParser::None => true,
        Outcome::Exited(_) => parse(stage.parser, &report_text(stage, output)).is_ok(),
    }
}

/// Run a cargo `stage` on a goway helper when `offload` is on; `None` means run it locally.
///
/// Falls back (returns `None`) on exit 125, a timeout, a signal, a spawn error or output the
/// stage's parser cannot read, so an unreachable pool never turns into a verdict
/// (frob:ticket 01M4W9XRMF6K8GPJCD23AX3CNZ).
fn offloaded(runner: &Runner, root: &Path, stage: &ToolStage, offload: bool) -> Option<Output> {
    if !offload || !is_cargo_stage(stage) {
        return None;
    }
    let args = goway_args(stage);
    let spec = Spec {
        program: Program::Tool {
            name: "goway".to_owned(),
        },
        args,
        cwd: Some(root.to_path_buf()),
        env: Vec::new(),
        timeout: Duration::from_secs(stage.timeout_secs),
        capture: true,
    };
    match runner.run(&spec) {
        Ok(output) if offload_usable(stage, &output) => {
            tracing::info!(stage = %stage.name, "tool stage ran on a goway helper");
            Some(output)
        }
        Ok(output) => {
            tracing::warn!(stage = %stage.name, status = %status_text(&output), "goway offload unusable; running locally");
            None
        }
        Err(err) => {
            tracing::warn!(stage = %stage.name, %err, "goway offload could not run; running locally");
            None
        }
    }
}

fn execute(
    runner: &Runner,
    root: &Path,
    stage: &ToolStage,
    trust: Option<&dyn ToolTrust>,
    prereqs: &Prereqs,
    offload: bool,
) -> StageResult {
    let pack = match vet(root, stage, stage, trust) {
        Ok(pack) => pack,
        Err(result) => return result,
    };
    // frob:ticket 01M4GKDSGA7ZSF99T7M5S319B4
    // frob:ticket 01M5MMEYZXZW5MNXSTMZ9F7SRN
    // Build output the stage reads is produced first; a failed prerequisite is Unresolved, never a verdict.
    // A uv-run stage in a checkout without `.venv` syncs the environment as its first prerequisite.
    if let Err(message) = ensure_prereqs(runner, root, stage, trust, prereqs) {
        return StageResult::Failed(message);
    }
    let pack = pack.as_ref();
    let parsed = stage.parser != ToolParser::None;
    let variant_stage;
    let mut stage = stage;
    if parsed {
        match tool_version(runner, root, stage, pack) {
            Err(result) => return result,
            Ok(version) => {
                tracing::info!(stage = %stage.name, version = version.as_deref().unwrap_or("unknown"), "tool version");
                if let VersionVerdict::Lag(why) = check_version(stage, version.as_deref()) {
                    return StageResult::Lag(why);
                }
                variant_stage = with_variant(stage, version.as_deref());
                stage = &variant_stage;
            }
        }
    }
    let mut artifact = Stale::Clear;
    let first = match offloaded(runner, root, stage, offload) {
        Some(output) => Ok(output),
        None => launch(runner, root, stage, pack, stage.args.clone()),
    };
    let launched = match first {
        Ok(o) if is_cargo_stage(stage) => {
            let (second, verdict) = retry_stale(
                &stage.name,
                o,
                |crates| {
                    for krate in crates {
                        if let Some(args) = clean_args(stage, krate) {
                            let cleaned = launch(runner, root, stage, pack, args);
                            tracing::info!(stage = %stage.name, krate, ok = cleaned.is_ok(), "cleaned package before rerun");
                        }
                    }
                },
                || launch(runner, root, stage, pack, stage.args.clone()),
            );
            artifact = verdict;
            second
        }
        other => other,
    };
    let result = run_stage_output(root, stage, launched);
    match artifact {
        Stale::Persists(crates) => hinted(result, &stale_hint(&crates)),
        Stale::Clear => result,
    }
}

/// Turn a finished (or failed) launch of `stage` into its [`StageResult`].
fn run_stage_output(
    root: &Path,
    stage: &ToolStage,
    launched: Result<Output, ExecError>,
) -> StageResult {
    let parsed = stage.parser != ToolParser::None;
    let output = match launched {
        Ok(o) => o,
        Err(err @ ExecError::NotFound { .. }) => {
            return StageResult::Missing(format!("could not run: {err}"));
        }
        // Any other run error (spawn or write I/O such as ENOSPC) means the gate never ran:
        // it is required evidence missing, never a pass (frob:ticket 01M4M27E8E0DK7XAQ2D7T0Q8TR).
        Err(err) => {
            tracing::error!(stage = %stage.name, %err, "tool stage could not run");
            return StageResult::Failed(failure(
                stage,
                &stage.args,
                &format!("could not run ({err})"),
                "not run",
                "",
            ));
        }
    };
    if !parsed {
        return abnormal(&output, stage)
            .map_or(StageResult::Done(Vec::new()), StageResult::Problem);
    }
    // A parsed stage exits nonzero when it has findings; only an undeclared status or unreadable output is a failure.
    let declared =
        matches!(output.status, Outcome::Exited(c) if stage_normal_exits(stage).contains(&c));
    if !declared {
        return StageResult::Failed(failure(
            stage,
            &stage.args,
            "exited abnormally",
            &status_text(&output),
            &output.stderr,
        ));
    }
    let text = report_text(stage, &output);
    if output.status != Outcome::Exited(0) && text.trim().is_empty() {
        return StageResult::Failed(failure(
            stage,
            &stage.args,
            "printed no output despite a findings exit",
            &status_text(&output),
            &output.stderr,
        ));
    }
    match parse(stage.parser, &text) {
        Ok(raws) => {
            tracing::info!(stage = %stage.name, findings = raws.len(), "tool output parsed");
            // frob:ticket 01M5HYTAQEYA72YHZWGHPACR52
            // griffe cannot see the package version, so a version bump that permits breakage is applied here.
            if stage.parser == ToolParser::GriffeText && !raws.is_empty() {
                return match crate::version_bump::gate_for(root, &stage.args) {
                    Gate::Allowed => StageResult::Done(Vec::new()),
                    Gate::Violation => StageResult::Done(raws),
                    Gate::Unresolved(why) => StageResult::Failed(failure(
                        stage,
                        &stage.args,
                        &format!("reported breaking changes but {why}"),
                        &status_text(&output),
                        &output.stderr,
                    )),
                };
            }
            StageResult::Done(raws)
        }
        Err(err) => StageResult::Failed(failure(
            stage,
            &stage.args,
            &format!("printed output its parser cannot read ({err})"),
            &status_text(&output),
            &output.stderr,
        )),
    }
}

/// [`vet`] with the refusal reduced to its message, for callers that only need the reason.
pub(crate) fn vet_message(
    root: &Path,
    stage: &ToolStage,
    declared: &ToolStage,
    trust: Option<&dyn ToolTrust>,
) -> Result<Option<ProcessPack>, String> {
    vet(root, stage, declared, trust).map_err(|result| match result {
        StageResult::Missing(m)
        | StageResult::Untrusted(m)
        | StageResult::Failed(m)
        | StageResult::Problem(m)
        | StageResult::Lag(m) => m,
        StageResult::Done(_) => String::new(),
    })
}

/// Resolve `stage`'s program and vet it under `trust`, for a caller that launches the stage itself.
///
/// # Errors
///
/// The reason (untrusted, refused or not found) when the program must not start.
// frob:ticket 01M9KJCTHFDMDFEDKJ7CAMNK7S
pub fn vet_stage(
    root: &Path,
    stage: &ToolStage,
    trust: &dyn ToolTrust,
) -> Result<ProcessPack, String> {
    match vet_message(root, stage, stage, Some(trust))? {
        Some(pack) => Ok(pack),
        None => Err(format!(
            "tool stage `{}` has no verified program",
            stage.name
        )),
    }
}

// frob:ticket 01M4D94J5J2TZEXTB8GH36992B
/// Run `stage`'s fix command `args` under the same trust gate as its check; `Err` is the reason it did not complete.
pub(crate) fn run_fix(
    root: &Path,
    stage: &ToolStage,
    trust: Option<&dyn ToolTrust>,
    args: &[String],
) -> Result<(), String> {
    let pack = vet_message(root, stage, stage, trust)?;
    let runner = Runner::new(Limits::default()).allow_tools([stage.command.clone()]);
    match launch(&runner, root, stage, pack.as_ref(), args.to_vec()) {
        Ok(o) if o.status == Outcome::Exited(0) => {
            tracing::info!(stage = %stage.name, "fix command finished");
            Ok(())
        }
        Ok(o) => Err(failure(
            stage,
            args,
            "fix command failed",
            &status_text(&o),
            &o.stderr,
        )),
        Err(err) => Err(failure(
            stage,
            args,
            &format!("fix command could not run ({err})"),
            "not run",
            "",
        )),
    }
}

/// Add a finding about the stage itself (no tool id) to `run`.
fn push_own(run: &mut ToolOutput, finding: Finding) {
    run.findings.push(ToolFinding {
        finding,
        source_rule: None,
    });
}

/// True when `stage` declares inputs and none of the scoped `files` matches one of them.
///
/// A stage without inputs, or an input glob that does not parse, never counts as untouched:
/// the stage runs (frob:ticket 01M4GRW6NH23YPTSAQERDRSZC5).
fn untouched(stage: &ToolStage, files: &std::collections::BTreeSet<String>) -> bool {
    if stage.inputs.is_empty() || files.iter().any(|f| IMPLICIT_INPUTS.contains(&f.as_str())) {
        return false;
    }
    match PatternSet::new(&stage.inputs, Dialect::Plain) {
        Ok(set) => !files.iter().any(|f| set.is_match(f)),
        Err(e) => {
            tracing::warn!(stage = %stage.name, glob = %e.glob(), error = %e, "bad tool input glob; the stage runs");
            false
        }
    }
}

/// The argument token a stage uses to ask for the affected cargo packages.
const PACKAGES_TOKEN: &str = "{packages}";

/// `stage` with its `{packages}` token expanded for `affected`, or `None` when no package is affected.
///
/// Unscoped runs and [`Affected::Everything`] expand to the stage's `unscoped_packages`; a named set
/// becomes one `-p <name>` pair per package. A stage without the token is returned unchanged.
fn expand_packages(stage: &ToolStage, affected: Option<&Affected>) -> Option<ToolStage> {
    if !stage.args.iter().any(|a| a == PACKAGES_TOKEN) {
        return Some(stage.clone());
    }
    let replacement: Vec<String> = match affected {
        Some(Affected::Packages(names)) if names.is_empty() => return None,
        Some(Affected::Packages(names)) => names
            .iter()
            .flat_map(|n| ["-p".to_owned(), n.clone()])
            .collect(),
        Some(Affected::Everything) | None => stage.unscoped_packages.clone(),
    };
    let mut out = stage.clone();
    out.args = stage
        .args
        .iter()
        .flat_map(|a| {
            if a == PACKAGES_TOKEN {
                replacement.clone()
            } else {
                vec![a.clone()]
            }
        })
        .collect();
    Some(out)
}

/// `stage` with each `{file}` token replaced by `./<path>`, or the refusal when `path` is not tracked.
///
/// The `./` prefix keeps a file named `-rf` from being read as an option (docs/design/shared/security.md section 2.4).
///
/// # Errors
///
/// A message naming the stage and the path when `path` is outside `tracked`.
// frob:ticket 01M3ZX7VJE22Y68R184Y9WQC2N
pub(crate) fn expand_file(
    stage: &ToolStage,
    path: &str,
    tracked: &std::collections::BTreeSet<String>,
) -> Result<ToolStage, String> {
    if !stage.args.iter().any(|a| a == FILE_TOKEN) {
        return Ok(stage.clone());
    }
    if !tracked.contains(path) {
        tracing::warn!(stage = %stage.name, path, "tool stage refused: path not tracked");
        return Err(format!(
            "tool stage `{}` refused: `{path}` is not a tracked path",
            stage.name
        ));
    }
    let mut out = stage.clone();
    out.args = stage
        .args
        .iter()
        .map(|a| {
            if a == FILE_TOKEN {
                format!("./{path}")
            } else {
                a.clone()
            }
        })
        .collect();
    Ok(out)
}

/// `planned` with every stage that takes a `{file}` token fanned out to one stage per matching file.
///
/// The candidates are the `scope` files, else every `tracked` file; a stage with `inputs` keeps
/// only the files they match. A stage left with no file is dropped. Stages without the token pass
/// through unchanged (frob:ticket 01M7CV0ZXC6PES5GJ3PAB09FA1).
pub(crate) fn expand_files(
    planned: Vec<Planned>,
    scope: Option<&std::collections::BTreeSet<String>>,
    tracked: &std::collections::BTreeSet<String>,
) -> Vec<Planned> {
    let candidates = scope.unwrap_or(tracked);
    let mut out = Vec::with_capacity(planned.len());
    for p in planned {
        if !p.stage.args.iter().any(|a| a == FILE_TOKEN) {
            out.push(p);
            continue;
        }
        let globs = (!p.stage.inputs.is_empty()).then(|| input_globs(&p.stage));
        let before = out.len();
        for path in candidates {
            let wanted = match &globs {
                Some(Some(set)) => set.is_match(path),
                Some(None) | None => true,
            };
            if !wanted || !tracked.contains(path) {
                continue;
            }
            match expand_file(&p.stage, path, tracked) {
                Ok(stage) => out.push(Planned {
                    stage,
                    excluded: p.excluded.clone(),
                }),
                Err(e) => tracing::warn!(error = %e, "per-file tool stage skipped"),
            }
        }
        tracing::info!(stage = %p.stage.name, files = out.len() - before, "per-file tool stage expanded");
    }
    out
}

/// A stage ready to run, with the package directories its memo key ignores.
#[derive(Debug, Clone)]
pub(crate) struct Planned {
    /// The stage with its `{packages}` token expanded.
    pub(crate) stage: ToolStage,
    /// Package directories outside the stage's cone (frob:ticket 01M6812DDVSJ26J6SH1FGKJCXP).
    pub(crate) excluded: Vec<String>,
}

#[cfg(test)]
impl Planned {
    /// A stage whose memo key covers every input file.
    pub(crate) fn plain(stage: ToolStage) -> Self {
        Self {
            stage,
            excluded: Vec::new(),
        }
    }
}

/// The stages a run executes: all of them unscoped, else those whose declared inputs the scope touches, with `{packages}` expanded.
///
/// A stage narrowed to a named package set also carries `outside`, the directories of the packages
/// outside that set's cone, so its memo ignores them.
pub(crate) fn applicable_stages(
    stages: &[ToolStage],
    scope_files: Option<&std::collections::BTreeSet<String>>,
    affected: Option<&Affected>,
    outside: &[String],
) -> Vec<Planned> {
    stages
        .iter()
        .filter_map(|stage| {
            if scope_files.is_some_and(|files| untouched(stage, files)) {
                tracing::info!(stage = %stage.name, "tool stage skipped: the scope touches none of its inputs");
                return None;
            }
            let expanded = expand_packages(stage, affected);
            if expanded.is_none() {
                tracing::info!(stage = %stage.name, "tool stage skipped: no cargo package is affected");
            }
            let narrowed = matches!(affected, Some(Affected::Packages(n)) if !n.is_empty())
                && stage.args.iter().any(|a| a == PACKAGES_TOKEN);
            expanded.map(|stage| Planned {
                stage,
                excluded: if narrowed { outside.to_vec() } else { Vec::new() },
            })
        })
        .collect()
}

/// One stage's outcome and wall time, as a worker thread produced it.
type Finished = (usize, StageResult, Duration, bool);

/// Tool stages running on background threads; [`ToolRun::finish`] joins them and builds the findings.
///
/// Stages that share a cargo target directory lock (every `cargo` command) run one after the
/// other on one thread, in configured order; every other stage gets a thread of its own, so
/// the run takes as long as its slowest group, not the sum of its stages
/// (frob:ticket 01M4D6NEQYAZEFFX3P0S2EJV2N).
pub(crate) struct ToolRun {
    root: std::path::PathBuf,
    stages: Vec<ToolStage>,
    workers: Vec<std::thread::JoinHandle<Vec<Finished>>>,
}

/// The lock group of a stage: stages with an equal key run serially.
fn group_key(stage: &ToolStage, index: usize) -> String {
    // `env VAR=x cargo ...` wraps cargo to set an env var and shares cargo's build lock
    // (frob:ticket 01M4DYPEJYZSKH9VDD1AJKH9PM).
    let wraps_cargo = stage.command == "env" && stage.args.iter().any(|a| a == "cargo");
    if stage.command == "cargo" || wraps_cargo {
        "cargo".to_owned()
    } else if stage.args.iter().any(|a| a.starts_with("./")) {
        // Per-file expansions of one stage share a thread rather than one thread per file.
        format!("stage-{}", stage.name)
    } else {
        format!("stage-{index}")
    }
}

/// Start `stages` on background threads and return at once; `None` when there are no stages.
pub(crate) fn start_tools(
    root: &Path,
    planned: &[Planned],
    memo: Option<&std::sync::Arc<dyn ToolMemo>>,
    trust: Option<&std::sync::Arc<dyn ToolTrust>>,
    setup: &[String],
    offload: bool,
) -> Option<ToolRun> {
    if planned.is_empty() {
        return None;
    }
    let stages: Vec<ToolStage> = planned.iter().map(|p| p.stage.clone()).collect();
    // One walk hashes the inputs for every stage; it is skipped when nothing can be memoized.
    let digests = memo
        .filter(|_| stages.iter().any(|s| !s.inputs.is_empty()))
        .and_then(|_| {
            let config = gob_walk::WalkConfig {
                size_cap: u64::MAX,
                ..gob_walk::WalkConfig::default()
            };
            match gob_walk::walk(root, &config) {
                Ok(w) => Some(w.files),
                Err(e) => {
                    tracing::warn!(error = %e, "tool memo disabled: the input walk failed");
                    None
                }
            }
        });
    let prereqs = std::sync::Arc::new(Prereqs::new(setup));
    let runner = std::sync::Arc::new(
        Runner::new(Limits::default()).allow_tools(
            stages
                .iter()
                .map(|s| s.command.clone())
                .chain(prereqs.programs(&stages))
                .chain(offload.then(|| "goway".to_owned())),
        ),
    );
    let mut groups: Vec<(String, Vec<usize>)> = Vec::new();
    for (i, stage) in stages.iter().enumerate() {
        let key = group_key(stage, i);
        match groups.iter_mut().find(|(k, _)| *k == key) {
            Some((_, members)) => members.push(i),
            None => groups.push((key, vec![i])),
        }
    }
    tracing::info!(
        stages = stages.len(),
        groups = groups.len(),
        "tool stages started"
    );
    let workers = groups
        .into_iter()
        .map(|(key, members)| {
            let runner = std::sync::Arc::clone(&runner);
            let prereqs = std::sync::Arc::clone(&prereqs);
            let root = root.to_path_buf();
            let work: Vec<(usize, ToolStage, Option<String>)> = members
                .into_iter()
                .map(|i| {
                    let key = digests
                        .as_deref()
                        .and_then(|f| memo_key(&stages[i], f, &planned[i].excluded));
                    (i, stages[i].clone(), key)
                })
                .collect();
            let memo = memo.cloned();
            let trust = trust.cloned();
            std::thread::spawn(move || {
                tracing::debug!(group = %key, "tool group running");
                work.into_iter()
                    .map(|(i, stage, key)| {
                        let started = Instant::now();
                        let hit = memo
                            .as_ref()
                            .zip(key.as_deref())
                            .and_then(|(m, k)| m.load(k))
                            .and_then(|p| serde_json::from_str::<Vec<RawFinding>>(&p).ok());
                        if let Some(raws) = hit {
                            tracing::info!(stage = %stage.name, "tool stage reused a recorded pass");
                            return (i, StageResult::Done(raws), started.elapsed(), true);
                        }
                        let result = execute(
                            &runner,
                            &root,
                            &stage,
                            trust.as_deref(),
                            &prereqs,
                            offload,
                        );
                        // Only a stage that ran to a verdict is recorded; failures are never reused.
                        if let (StageResult::Done(raws), Some(m), Some(k)) =
                            (&result, memo.as_ref(), key.as_deref())
                            && let Ok(payload) = serde_json::to_string(raws)
                        {
                            m.store(k, &payload);
                        }
                        (i, result, started.elapsed(), false)
                    })
                    .collect()
            })
        })
        .collect();
    Some(ToolRun {
        root: root.to_path_buf(),
        stages,
        workers,
    })
}

impl ToolRun {
    /// Wait for every stage and return its findings in configured stage order.
    ///
    /// Each stage is timed outside the budget with its own duration, so the per-stage
    /// timing still adds up to more than the wall time when stages overlapped.
    /// Findings of parsed stages carry spans interned into `files`; failures and version lag
    /// yield at most one `TOOL001` per stage.
    pub(crate) fn finish(self, timing: &mut Timing, files: &mut FileInterner) -> ToolOutput {
        let mut done: Vec<Finished> = Vec::with_capacity(self.stages.len());
        for worker in self.workers {
            match worker.join() {
                Ok(mut part) => done.append(&mut part),
                Err(panic) => std::panic::resume_unwind(panic),
            }
        }
        done.sort_by_key(|(i, _, _, _)| *i);
        let id: RuleId = Tool001
            .meta()
            .rule_id()
            .unwrap_or_else(|e| unreachable!("derive validates the id: {e}"));
        let mut out = ToolOutput::default();
        for (index, result, took, cached) in done {
            let stage = &self.stages[index];
            let suffix = if cached { " (cached)" } else { "" };
            timing.push(format!("tool:{}{suffix}", stage.name), took, false);
            let part = stage_findings(&self.root, &id, stage, result, files);
            out.findings.extend(part.findings);
            out.suppressed.extend(part.suppressed);
        }
        out
    }
}

// frob:ticket 01M9GMGW508PK9ZTA75PP5ST4S
/// The findings one finished stage contributes.
fn stage_findings(
    root: &Path,
    id: &RuleId,
    stage: &ToolStage,
    result: StageResult,
    files: &mut FileInterner,
) -> ToolOutput {
    let mut out = ToolOutput::default();
    {
        let unresolved = |message: String| {
            Finding::new(id.clone(), Severity::Unresolved, None, message, &stage.name)
        };
        match result {
            StageResult::Done(raws) => {
                let found = to_findings(root, stage, &raws, files);
                tracing::info!(stage = %stage.name, findings = found.findings.len(), suppressed = found.suppressed.len(), "tool stage passed");
                out.findings.extend(found.findings);
                out.suppressed.extend(found.suppressed);
            }
            StageResult::Lag(why) => {
                tracing::warn!(stage = %stage.name, %why, "tool schema lag; output discarded");
                push_own(
                    &mut out,
                    unresolved(format!(
                        "tool stage `{}` ({}) {why} (schema lag)",
                        stage.name, stage.command
                    )),
                );
            }
            StageResult::Missing(p) if stage.optional => {
                tracing::warn!(stage = %stage.name, problem = %p, "optional tool binary missing");
                push_own(
                    &mut out,
                    unresolved(format!(
                        "tool stage `{}` ({}) {p} (optional)",
                        stage.name, stage.command
                    )),
                );
            }
            StageResult::Untrusted(message) => {
                tracing::warn!(stage = %stage.name, %message, "tool stage untrusted; not run");
                push_own(
                    &mut out,
                    unresolved(message).with_required(RequiredReason::ToolFailed {
                        stage: stage.name.clone(),
                    }),
                );
            }
            StageResult::Failed(message) => {
                tracing::warn!(stage = %stage.name, %message, "tool stage failed to produce evidence");
                push_own(
                    &mut out,
                    unresolved(message).with_required(RequiredReason::ToolFailed {
                        stage: stage.name.clone(),
                    }),
                );
            }
            StageResult::Missing(p) => {
                tracing::warn!(stage = %stage.name, problem = %p, "tool binary missing");
                let message = format!(
                    "{}; remedy: {}",
                    failure(stage, &stage.args, &p, "not run", ""),
                    missing_remedy(stage)
                );
                push_own(
                    &mut out,
                    unresolved(message).with_required(RequiredReason::ToolFailed {
                        stage: stage.name.clone(),
                    }),
                );
            }
            StageResult::Problem(p) if stage.fail_on_nonzero => {
                tracing::warn!(stage = %stage.name, problem = %p, "tool stage failed");
                push_own(
                    &mut out,
                    Finding::new(
                        id.clone(),
                        Severity::Error,
                        None,
                        format!("tool stage `{}` ({}) {p}", stage.name, stage.command),
                        &stage.name,
                    ),
                );
            }
            StageResult::Problem(p) => {
                tracing::info!(stage = %stage.name, problem = %p, "tool stage failed (not gating)");
            }
        }
    }
    out
}

#[allow(
    clippy::disallowed_methods,
    reason = "tests read the log a fake tool wrote to a temp dir"
)]
#[cfg(test)]
mod tests;
