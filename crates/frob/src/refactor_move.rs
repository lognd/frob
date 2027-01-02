//! `frob refactor move FROM TO [--apply]`: move a file or directory and rewrite the text pins that name it
//! (docs/design/shared/refactoring.md, slice R2). The plan is the default; `--apply` writes it through the shared
//! all-or-nothing rewrite engine (`gob_fs::commit_atomic`). Slice R3 also carries `frob.lock` rows and baseline keys of a
//! pure move to the new path (`refactor_rekey`, `refactor_stage`); slice R4 carries `grimble.lock` rows and
//! `accept:PATH:RULE` approvals the same way; grants and `owns` globs stay deferred.

// frob:ticket 01MAE08QD24HNS913A3J604SVY

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use gob_cli::clap::{ArgMatches, Command as ClapCommand};
use gob_cli::{CliError, Command, Context, Outcome, Payload, Refusal, RefusalClass};
use gob_diagnostics::RemedyCommand;
use schemars::JsonSchema;
use serde::Serialize;

use crate::pretty::PrettyExt;
use crate::refactor_carry::{Carry, collect};
use crate::refactor_cmd::gather;
use crate::refactor_pins::{MANUAL, Pin, REKEY, REWRITE};
use crate::refactor_rekey::LockPlan;
use crate::refactor_stage::{Job, StageError, Staged, stage};
use crate::refactor_target::{Target, TargetError};
use crate::workspace::Located;

/// The schema id of `frob refactor move --json` data.
pub const SCHEMA_ID: &str = "frob.refactor.plan/1";

/// Pin kinds whose text this verb rewrites.
pub(crate) const TEXT_KINDS: [&str; 3] = ["frob:tests", "frob:doc", "accept"];

// frob:ticket 01MAJWJH9NY23V3F13HVAKG1VN
/// Say the plan was written: set `applied` and turn every `planned` step into `done`.
pub(crate) fn mark_applied(applied: &mut bool, steps: &mut [Step]) {
    *applied = true;
    for s in steps.iter_mut().filter(|s| s.status == "planned") {
        "done".clone_into(&mut s.status);
    }
}

/// One step of the plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Step {
    /// `git`, `rewrite`, `rekey`, `reapprove` or `manual`.
    pub class: String,
    /// What the step touches: `move`, a pin kind.
    pub kind: String,
    /// The file the step writes, or the pin's file.
    pub file: String,
    /// One-based line of a rewritten pin.
    pub line: Option<u32>,
    /// `planned`, `done`, `deferred` (a later slice writes it) or `manual`.
    pub status: String,
    /// What the step does or why it is left.
    pub note: String,
    /// The command that finishes a deferred or manual step.
    pub command: Option<String>,
}

/// One symbol of a symbol move: its old symref and the symref it has after the move.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct SymbolMove {
    /// The old symref.
    pub from: String,
    /// The new symref (`TO_FILE::name`).
    pub to: String,
}

/// Output of `frob refactor move`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct PlanData {
    /// Always `frob.refactor.plan/1`.
    pub schema: String,
    /// The old path, or the old symref of a symbol move (several symrefs joined by `, `).
    pub from: String,
    /// The new path, or the new symref of a symbol move (several joined by `, `).
    pub to: String,
    /// Each symbol of a symbol move, in the order given; empty for a file or directory.
    pub moves: Vec<SymbolMove>,
    /// `file`, `dir` or `symbol`.
    pub kind: String,
    /// True once the plan was written.
    pub applied: bool,
    /// Digest over every input text the plan was built from; pass it back as `--plan-digest` to refuse a changed tree.
    pub plan_digest: String,
    /// Every step, git move first.
    pub steps: Vec<Step>,
    /// Files written (their final paths) when applied; those that would be written otherwise.
    pub files: Vec<String>,
}

/// The flags of `refactor move`, declared once.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct Args {
    #[arg(
        required = true,
        num_args = 2..,
        value_names = ["FROM", "TO"],
        help = "FROM then TO: the file or directory to move, or one or more symbols as path::name or path::Type.method; TO is where it goes (must not exist), for symbols the destination file"
    )]
    paths: Vec<String>,
    #[arg(long, help = "Write the plan (default: only print it)")]
    apply: bool,
    #[arg(
        long,
        value_name = "DIGEST",
        help = "Refuse E-REFACTOR-PLAN-STALE unless the inputs still hash to this plan_digest"
    )]
    plan_digest: Option<String>,
    #[arg(
        long,
        help = "Symbol form only: the code is already moved (the new symbol resolves, the old does not); also rekey baseline keys"
    )]
    source_done: bool,
}

/// Use when you move a symbol (`path::name`) to another file, or a file or directory, and want every frob text pin that names it rewritten and its lock rows, `grimble.lock` rows, accept approvals and baseline keys rekeyed (digests unchanged, refused if one would change); prints the plan, `--apply` writes it, then run `frob check`; a symbol move rewrites only `frob:tests` and accept-at text, lists lock rows to re-attest and owner, capability and Cargo changes as manual, and you move the code in your editor (then add `--source-done`).
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "refactor move",
    next = "check",
    topic = "refactor",
    example = "refactor move crates/a/src/old.rs crates/a/src/new.rs",
    product = "frob",
    idempotent = false,
    exits(ok, usage, refused, internal)
)]
pub struct RefactorMove {
    from: Vec<String>,
    to: String,
    apply: bool,
    plan_digest: Option<String>,
    source_done: bool,
}

/// A refusal that names the command to run next.
pub(crate) fn refusal(
    code: &str,
    class: RefusalClass,
    message: String,
    remedy: &str,
    next: RemedyCommand,
) -> CliError {
    Refusal::new(code, class, message)
        .with_remedy(remedy)
        .with_command(next)
        .into()
}

/// The command that previews a move.
fn preview(from: &str, to: &str) -> RemedyCommand {
    RemedyCommand::new("frob", "refactor move")
        .arg(from)
        .arg(to)
}

/// The refusal for an argument that is not a repo-relative file or directory path.
fn bad_target(arg: &str, e: &TargetError) -> CliError {
    let message = match e {
        TargetError::Empty => "the path is empty".to_owned(),
        TargetError::Outside(a) => format!("`{a}` is not a path inside this repository"),
    };
    refusal(
        "E-REFACTOR-TARGET",
        RefusalClass::UsageError,
        format!("{message} (`{arg}`)"),
        "pass repo-relative paths, or path::name and a destination file for a symbol",
        preview("crates/a/src/old.rs", "crates/a/src/new.rs"),
    )
}

/// One text edit planned for a file.
#[derive(Debug, Clone)]
pub(crate) struct Planned {
    /// The final repo-relative path (after the move).
    pub(crate) file: String,
    pub(crate) before: String,
    pub(crate) after: String,
    pub(crate) lines: Vec<u32>,
}

/// True when `c` may continue a path component.
fn path_char(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | '/')
}

/// `line` with every standalone mention of `old` replaced by `new`; a mention is not part of a longer path, and a directory mention is followed by `/`.
pub(crate) fn replace_path(line: &str, old: &str, new: &str, is_dir: bool) -> (String, usize) {
    let mut out = String::with_capacity(line.len());
    let (mut rest, mut count) = (line, 0);
    while let Some(i) = rest.find(old) {
        let (head, tail) = (&rest[..i], &rest[i + old.len()..]);
        let left_ok = head.chars().next_back().is_none_or(|c| !path_char(c));
        let right = tail.chars().next();
        let right_ok = if is_dir {
            right == Some('/')
        } else {
            right.is_none_or(|c| !path_char(c))
        };
        out.push_str(head);
        if left_ok && right_ok {
            out.push_str(new);
            count += 1;
        } else {
            out.push_str(old);
        }
        rest = tail;
    }
    out.push_str(rest);
    (out, count)
}

/// Rewrite the lines of `body` that hold a pin: line `start` alone, or (for a `.grmb` clause) up to the line that ends it with `;`.
pub(crate) fn rewrite_lines(
    body: &str,
    pins: &BTreeSet<(u32, bool)>,
    replace: &dyn Fn(&str) -> (String, usize),
) -> (String, Vec<u32>) {
    let mut wanted = BTreeSet::new();
    let lines: Vec<&str> = body.split_inclusive('\n').collect();
    for &(line, clause) in pins {
        let start = usize::try_from(line).unwrap_or(1).saturating_sub(1);
        let end = if clause {
            (start..lines.len())
                .find(|&n| lines[n].contains(';'))
                .unwrap_or(start)
        } else {
            start
        };
        wanted.extend(start..=end);
    }
    let mut changed = Vec::new();
    let mut out = String::with_capacity(body.len());
    for (n, l) in lines.iter().enumerate() {
        if wanted.contains(&n) {
            let (new_line, count) = replace(l);
            if count > 0 {
                changed.push(u32::try_from(n + 1).unwrap_or(u32::MAX));
            }
            out.push_str(&new_line);
        } else {
            out.push_str(l);
        }
    }
    (out, changed)
}

/// The path a file has after the move: `path` itself, or `path` re-rooted under `to`.
fn mapped(path: &str, target: &Target, to: &str) -> String {
    if path == target.path {
        to.to_owned()
    } else {
        path.strip_prefix(&format!("{}/", target.path))
            .filter(|_| target.is_dir)
            .map_or_else(|| path.to_owned(), |rest| format!("{to}/{rest}"))
    }
}

/// The text edits of every rewritable pin, grouped per file; a moved file is read at its old path and keyed at its new one.
fn plan_edits(root: &Path, pins: &[Pin], target: &Target, to: &str) -> Vec<Planned> {
    let mut by_file: BTreeMap<&str, BTreeSet<(u32, bool)>> = BTreeMap::new();
    for p in pins
        .iter()
        .filter(|p| p.effect == REWRITE && TEXT_KINDS.contains(&p.kind.as_str()))
    {
        if let Some(line) = p.line {
            by_file
                .entry(&p.file)
                .or_default()
                .insert((line, p.kind == "accept"));
        }
    }
    let mut out = Vec::new();
    for (file, lines) in by_file {
        let Ok(before) = std::fs::read_to_string(root.join(file)) else {
            continue;
        };
        let (after, changed) = rewrite_lines(&before, &lines, &|l| {
            replace_path(l, &target.path, to, target.is_dir)
        });
        if !changed.is_empty() {
            out.push(Planned {
                file: mapped(file, target, to),
                before,
                after,
                lines: changed,
            });
        }
    }
    out
}

// frob:ticket 01MAKA8XZA1X8J3EDM8DATBMRE
/// True for a prose mention on a line the plan already rewrites, which needs no manual step of its own.
pub(crate) fn prose_rewritten(pin: &Pin, edits: &[Planned]) -> bool {
    pin.kind == crate::refactor_prose::KIND
        && edits
            .iter()
            .any(|e| e.file == pin.file && pin.line.is_some_and(|l| e.lines.contains(&l)))
}

/// A pin this slice leaves to the command in its `fix_command` (grants, unsigned-only approvals and the rest).
pub(crate) fn deferred(pin: &Pin) -> Step {
    let manual = pin.effect == MANUAL;
    Step {
        class: pin.effect.clone(),
        kind: pin.kind.clone(),
        file: pin.file.clone(),
        line: pin.line,
        status: if manual { "manual" } else { "deferred" }.to_owned(),
        note: pin.fix.clone(),
        command: pin.fix_command.clone(),
    }
}

// frob:ticket 01MAKA8XZA1X8J3EDM8DATBMRE
/// The digest over what the plan was built from: both paths and every before text.
fn digest(from: &str, to: &str, edits: &[Planned], pins: &[Pin], carry: &Carry) -> String {
    let mut h = blake3::Hasher::new();
    for part in [from, to] {
        h.update(part.as_bytes());
        h.update(&[0]);
    }
    for e in edits {
        h.update(e.file.as_bytes());
        h.update(&[0]);
        h.update(e.before.as_bytes());
        h.update(&[0]);
    }
    for old in carry.old_keys() {
        h.update(old.as_bytes());
        h.update(&[0]);
    }
    for p in pins
        .iter()
        .filter(|p| p.kind == crate::refactor_prose::KIND)
    {
        h.update(format!("{}:{:?}:{}", p.file, p.line, p.key).as_bytes());
        h.update(&[0]);
    }
    h.finalize().to_hex().to_string()
}

/// True when `a` and `b` name the same existing file (a case-only rename on a case-insensitive disk).
fn same_file(a: &Path, b: &Path) -> bool {
    matches!((gob_fs::canonical(a), gob_fs::canonical(b)), (Ok(x), Ok(y)) if x == y)
}

/// Run `git mv from to` in `root`; false when git refuses (an untracked path).
fn git_mv(root: &Path, from: &str, to: &str) -> bool {
    let Ok(repo) = gob_git::Repo::discover(root) else {
        return false;
    };
    repo.git(root, &["mv", "--", from, to], &gob_git::GitOpts::default())
        .is_ok_and(|o| o.ok())
}

// frob:ticket 01MAE08QD24HNS913A3J604SVY
/// Create the directory that will hold `to` (repo-relative); nothing when it has no parent.
fn ensure_parent(root: &Path, to: &str) -> std::io::Result<()> {
    root.join(to)
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
}

// frob:ticket 01MAE08QD24HNS913A3J604SVY
/// One rename step: `git mv` when git tracks the path, a plain rename otherwise.
fn move_step(root: &Path, a: &str, b: &str) -> std::io::Result<()> {
    git_mv(root, a, b)
        .then_some(())
        .map_or_else(|| std::fs::rename(root.join(a), root.join(b)), Ok)
}

// frob:ticket 01MAE08QD24HNS913A3J604SVY
/// The rename steps that move `from` to `to`: one, or two through a temporary name for a case-only rename.
fn move_steps(from: &str, to: &str) -> Vec<(String, String)> {
    if from.eq_ignore_ascii_case(to) {
        let tmp = format!("{from}.frob-move-tmp");
        vec![(from.to_owned(), tmp.clone()), (tmp, to.to_owned())]
    } else {
        vec![(from.to_owned(), to.to_owned())]
    }
}

// frob:ticket 01MAE08QD24HNS913A3J604SVY
/// Move `from` to `to` (both repo-relative), staging the rename when git tracks it and going through a temporary name for a case-only rename.
fn move_path(root: &Path, from: &str, to: &str) -> std::io::Result<()> {
    ensure_parent(root, to)?;
    move_steps(from, to)
        .iter()
        .try_for_each(|(a, b)| move_step(root, a, b))
}

/// The refusals before anything is planned: the source must exist and the destination must not.
fn check_paths(root: &Path, from: &Target, to: &Target) -> Result<(), CliError> {
    if from.is_symref || to.is_symref {
        return Err(bad_target(
            &from.text,
            &TargetError::Outside("a symbol (path::name)".to_owned()),
        ));
    }
    if !root.join(&from.path).exists() {
        return Err(refusal(
            "E-MOVE-MISSING",
            RefusalClass::UsageError,
            format!("`{}` does not exist", from.path),
            "name an existing file or directory",
            RemedyCommand::new("frob", "refactor list").arg(&from.path),
        ));
    }
    let inside = to.path.starts_with(&format!("{}/", from.path));
    let target = root.join(&to.path);
    if inside || (target.exists() && !same_file(&root.join(&from.path), &target)) {
        return Err(refusal(
            "E-MOVE-EXISTS",
            RefusalClass::GuardNeedsAction,
            format!(
                "`{}` already exists (or lies inside `{}`)",
                to.path, from.path
            ),
            "move to a path that does not exist, or remove the existing one first",
            preview(&from.path, &format!("{}.moved", to.path)),
        ));
    }
    Ok(())
}

/// The rekey steps of one lock plan: one per carried key, digests and attester unchanged.
fn lock_steps(lock: &LockPlan, kind: &str, file: &str) -> Vec<Step> {
    lock.all()
        .map(|r| Step {
            class: REKEY.to_owned(),
            kind: kind.to_owned(),
            file: file.to_owned(),
            line: None,
            status: "planned".to_owned(),
            note: format!(
                "{} -> {}: the key moves, digests and attester stay (refused if a digest would change)",
                r.old, r.new
            ),
            command: None,
        })
        .collect()
}

/// A baseline key that names the path: replaced at `--apply` when a full check finds the same finding at the new path.
fn baseline_step(pin: &Pin) -> Step {
    Step {
        class: REKEY.to_owned(),
        kind: "baseline".to_owned(),
        file: pin.file.clone(),
        line: None,
        status: "planned".to_owned(),
        note: format!(
            "{}: replaced by the same finding's fingerprint at the new path when a full check finds it, else left; BASE001 reads a new key as growth until reviewed",
            pin.key
        ),
        command: None,
    }
}

/// True for a pin this slice rekeys itself (a live lock row or a baseline key) instead of deferring.
fn rekeyed_here(pin: &Pin) -> bool {
    (pin.kind == "lock" && pin.effect == REKEY) || pin.kind == "baseline"
}

/// True for an approval pin whose subject the plan re-keys.
fn approval_carried(pin: &Pin, carry: &Carry) -> bool {
    pin.kind == "approval" && carry.approvals.rows.iter().any(|r| r.old == pin.key)
}

// frob:ticket 01MAKA8XZA1X8J3EDM8DATBMRE
/// The plan's steps: the move, one rewrite per edited file, the rekeys, then every pin left to a later command.
fn plan_steps(from: &str, to: &str, edits: &[Planned], pins: &[Pin], carry: &Carry) -> Vec<Step> {
    let mut steps = vec![Step {
        class: "git".to_owned(),
        kind: "move".to_owned(),
        file: format!("{from} -> {to}"),
        line: None,
        status: "planned".to_owned(),
        note: "git mv; imports and `mod` lines are code, so run `cargo check` after".to_owned(),
        command: None,
    }];
    for e in edits {
        for &line in &e.lines {
            steps.push(Step {
                class: "rewrite".to_owned(),
                kind: "text".to_owned(),
                file: e.file.clone(),
                line: Some(line),
                status: "planned".to_owned(),
                note: format!("replace `{from}` with `{to}`"),
                command: None,
            });
        }
    }
    steps.extend(lock_steps(&carry.lock, "lock", "frob.lock"));
    steps.extend(lock_steps(&carry.grimble, "grimble-lock", "grimble.lock"));
    steps.extend(lock_steps(&carry.approvals, "approval", "frob.lock"));
    steps.extend(
        pins.iter()
            .filter(|p| p.kind == "baseline")
            .map(baseline_step),
    );
    steps.extend(
        pins.iter()
            .filter(|p| p.effect != REWRITE || !TEXT_KINDS.contains(&p.kind.as_str()))
            .filter(|p| p.effect != "follows")
            .filter(|p| !rekeyed_here(p) && !approval_carried(p, carry))
            .filter(|p| !prose_rewritten(p, edits))
            .map(deferred),
    );
    steps
}

/// The rendered plan: one line per step, then what to run next.
fn render(data: &PlanData) -> Vec<String> {
    let verb = if data.applied { "applied" } else { "plan" };
    let mut rows = vec![format!(
        "{verb}: move {} {} -> {}",
        data.kind, data.from, data.to
    )];
    for s in &data.steps {
        let at = s
            .line
            .map_or_else(|| s.file.clone(), |l| format!("{}:{l}", s.file));
        rows.push(format!("{:<9} {:<8} {at}  {}", s.status, s.class, s.note));
        if let Some(c) = &s.command {
            rows.push(format!("          run: {c}"));
        }
    }
    rows.push(if data.applied {
        "next: cargo check, then frob check (lock, grimble.lock and approval rows and baseline keys were rekeyed, digests unchanged); run the deferred commands above".to_owned()
    } else {
        format!(
            "next: frob refactor move {} {} --apply --plan-digest {}",
            data.from, data.to, data.plan_digest
        )
    });
    rows
}

impl Command for RefactorMove {
    type Data = PlanData;

    fn configure(cmd: ClapCommand) -> ClapCommand {
        gob_cli::augment::<Args>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let mut a = gob_cli::parse::<Args>(m)?;
        let to = a.paths.pop().unwrap_or_default();
        Ok(Self {
            from: a.paths,
            to,
            apply: a.apply,
            plan_digest: a.plan_digest,
            source_done: a.source_done,
        })
    }

    // frob:ticket 01MAE08QD24HNS913A3J604SVY
    // frob:ticket 01MAKA8ZH3PHQ28AT7H05E6Z64
    // frob:ticket 01MAKF7SQZ942CJ6HB7281TSBF
    #[allow(clippy::too_many_lines)] // one linear plan, judge and write flow
    fn run(&self, ctx: &Context) -> Outcome<PlanData> {
        let (_, root) = Located::discover(&ctx.cwd).into_repo()?;
        let mut froms = Vec::new();
        for arg in &self.from {
            froms.push(Target::parse(arg, &root).map_err(|e| bad_target(arg, &e))?);
        }
        let to = Target::parse(&self.to, &root).map_err(|e| bad_target(&self.to, &e))?;
        let first = self.from.first().map_or("", String::as_str);
        if froms.iter().any(|f| f.is_symref) {
            if let Some(bad) = froms.iter().find(|f| !f.is_symref) {
                return Err(refusal(
                    "E-REFACTOR-TARGET",
                    RefusalClass::UsageError,
                    format!(
                        "`{}` is a path but the other sources are symbols; one plan moves either symbols (path::name) or one file or directory",
                        bad.text
                    ),
                    "run one `frob refactor move` per file or directory, and one for the symbols",
                    preview(first, &self.to),
                ));
            }
            let data = crate::refactor_move_symbol::run(
                ctx,
                &root,
                &froms,
                &to,
                (self.apply, self.plan_digest.as_deref(), self.source_done),
            )?;
            return Ok(symbol_payload(data, self.source_done));
        }
        if froms.len() > 1 {
            return Err(refusal(
                "E-REFACTOR-TARGET",
                RefusalClass::UsageError,
                "several sources are accepted only for symbols (path::name); a file or directory moves one at a time".to_owned(),
                "run one `frob refactor move FROM TO` per file or directory",
                preview(first, &self.to),
            ));
        }
        let from = froms.remove(0);
        if self.source_done {
            return Err(refusal(
                "E-REFACTOR-TARGET",
                RefusalClass::UsageError,
                "--source-done applies to a symbol move (`frob refactor move path::name TO_FILE`), not to a file or directory".to_owned(),
                "drop --source-done, or pass a symbol as FROM",
                preview(first, &self.to),
            ));
        }
        check_paths(&root, &from, &to)?;
        let (pins, _) = gather(ctx, &root, &from)?;
        let mut edits = plan_edits(&root, &pins, &from, &to.path);
        let linked = md_edits(&root, &from, &to.path, &mut edits);
        edits.extend(linked);
        let carry = collect(&root, &from, &to.path);
        let plan_digest = digest(&from.path, &to.path, &edits, &pins, &carry);
        if self
            .plan_digest
            .as_deref()
            .is_some_and(|d| d != plan_digest)
        {
            return Err(refusal(
                "E-REFACTOR-PLAN-STALE",
                RefusalClass::GuardNeedsAction,
                "the files the plan was built from changed since it was printed".to_owned(),
                "print the plan again and review it",
                preview(&from.path, &to.path),
            ));
        }
        let data = PlanData {
            schema: SCHEMA_ID.to_owned(),
            from: from.path.clone(),
            to: to.path.clone(),
            moves: Vec::new(),
            kind: if from.is_dir { "dir" } else { "file" }.to_owned(),
            applied: self.apply,
            plan_digest,
            steps: plan_steps(&from.path, &to.path, &edits, &pins, &carry),
            files: planned_files(&edits, &carry),
        };
        let data = if self.apply {
            crate::refactor_lease::require_lease(
                ctx,
                &root,
                &[(&from.path, from.is_dir), (&to.path, from.is_dir)]
                    .map(|(path, is_dir)| crate::refactor_lease::Written { path, is_dir }),
            )?;
            let job = Job {
                root: &root,
                target: &from,
                to: &to.path,
                carry: &carry,
            };
            apply(ctx, &job, &edits, data)?
        } else {
            data
        };
        tracing::info!(from = %data.from, to = %data.to, applied = data.applied, "refactor move");
        let rows = render(&data);
        let next = if data.applied {
            RemedyCommand::new("frob", "check")
        } else {
            preview(&data.from, &data.to)
                .switch("apply")
                .flag("plan-digest", data.plan_digest.clone())
        };
        Ok(Payload::new(data).with_pretty(rows).with_next(next))
    }
}

// frob:ticket 01MAJWJH9NY23V3F13HVAKG1VN
// frob:ticket 01MAKF7SQZ942CJ6HB7281TSBF
/// The payload of a symbol move: its steps, and the command to run next.
fn symbol_payload(data: PlanData, source_done: bool) -> Payload<PlanData> {
    let dest = data
        .to
        .split_once("::")
        .map_or(data.to.as_str(), |(f, _)| f);
    let rows = render_symbol(&data, source_done);
    let next = if data.applied {
        RemedyCommand::new("frob", "check")
    } else {
        let p = data
            .moves
            .iter()
            .fold(RemedyCommand::new("frob", "refactor move"), |c, m| {
                c.arg(&m.from)
            })
            .arg(dest)
            .switch("apply")
            .flag("plan-digest", data.plan_digest.clone());
        if source_done {
            p.switch("source-done")
        } else {
            p
        }
    };
    Payload::new(data).with_pretty(rows).with_next(next)
}

// frob:ticket 01MAJWJH9NY23V3F13HVAKG1VN
// frob:ticket 01MAKF7SQZ942CJ6HB7281TSBF
/// The rendered symbol plan: one line per step, then what to run next.
fn render_symbol(data: &PlanData, source_done: bool) -> Vec<String> {
    let verb = if data.applied { "applied" } else { "plan" };
    let mut rows = vec![format!("{verb}: move symbol {} -> {}", data.from, data.to)];
    for s in &data.steps {
        let at = s
            .line
            .map_or_else(|| s.file.clone(), |l| format!("{}:{l}", s.file));
        rows.push(format!("{:<9} {:<9} {at}  {}", s.status, s.class, s.note));
        if let Some(c) = &s.command {
            rows.push(format!("          run: {c}"));
        }
    }
    let dest = data
        .to
        .split_once("::")
        .map_or(data.to.as_str(), |(f, _)| f);
    let froms = data
        .moves
        .iter()
        .map(|m| m.from.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    rows.push(if !data.applied {
        format!(
            "next: frob refactor move {froms} {dest} --apply --plan-digest {}{}",
            data.plan_digest,
            if source_done { " --source-done" } else { "" }
        )
    } else if source_done {
        "next: cargo check, then frob check; run the deferred and manual commands above".to_owned()
    } else {
        "next: move the code in your editor, then `frob refactor move ... --apply --source-done` to rekey baseline keys, then cargo check and frob check".to_owned()
    });
    rows
}

// frob:ticket 01MAE08QD24HNS913A3J604SVY
/// True for a path with a Markdown extension, any case.
fn is_md(p: &str) -> bool {
    Path::new(p)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("md"))
}

// frob:ticket 01MAE08QD24HNS913A3J604SVY
/// Markdown links to a moved `.md` page, rewritten by the same engine `frob doc remap` uses; edits to a file already planned are merged.
fn md_edits(root: &Path, from: &Target, to: &str, planned: &mut [Planned]) -> Vec<Planned> {
    if from.is_dir || !is_md(&from.path) || !is_md(to) {
        return Vec::new();
    }
    let probe = format!("[moved]\n\"{}\" = \"{to}\"\n", from.path);
    let Ok(map) = frob_doc::MovedMap::parse(&probe) else {
        return Vec::new();
    };
    let Ok(files) = crate::refactor_cmd::walked(root) else {
        return Vec::new();
    };
    let mut added = Vec::new();
    for entry in files
        .iter()
        .filter(|f| frob_doc::in_scope(&f.path) && f.path != from.path)
    {
        let Ok(old) = std::fs::read_to_string(root.join(&entry.path)) else {
            continue;
        };
        let current = planned.iter_mut().find(|p| p.file == entry.path);
        let base = current.as_ref().map_or(old.as_str(), |p| p.after.as_str());
        let Ok(Some(new)) = frob_doc::remap_text(&entry.path, base, &map) else {
            continue;
        };
        let lines: Vec<u32> = base
            .lines()
            .zip(new.lines())
            .enumerate()
            .filter(|(_, (a, b))| a != b)
            .map(|(n, _)| u32::try_from(n + 1).unwrap_or(u32::MAX))
            .collect();
        match current {
            Some(p) => {
                p.after = new;
                p.lines.extend(lines);
            }
            None => added.push(Planned {
                file: entry.path.clone(),
                before: old,
                after: new,
                lines,
            }),
        }
    }
    added
}

// frob:ticket 01MAE08QD24HNS913A3J604SVY
/// Write every edit all-or-nothing at its final path.
pub(crate) fn write_edits(root: &Path, edits: &[Planned]) -> Result<(), gob_fs::CommitError> {
    let writes: Vec<gob_fs::Edit> = edits
        .iter()
        .map(|e| gob_fs::Edit {
            path: root.join(&e.file),
            before: Some(e.before.clone()),
            after: e.after.clone(),
        })
        .collect();
    gob_fs::commit_atomic(&writes)
}

// frob:ticket 01MAE08QD24HNS913A3J604SVY
/// Move the path back after a failed write and refuse with the stale-plan error.
fn undo_move(root: &Path, from: &Target, to: &str, e: &dyn std::fmt::Display) -> CliError {
    let back = move_path(root, to, &from.path);
    refusal(
        "E-REFACTOR-PLAN-STALE",
        RefusalClass::GuardNeedsAction,
        format!(
            "{e}; the move was {}",
            if back.is_ok() { "undone" } else { "NOT undone" }
        ),
        "print the plan again and review it",
        preview(&from.path, to),
    )
}

// frob:ticket 01MAE08QD24HNS913A3J604SVY
/// Mark the plan applied and every planned step done.
fn mark_done(mut data: PlanData) -> PlanData {
    data.applied = true;
    for s in data.steps.iter_mut().filter(|s| s.status == "planned") {
        "done".clone_into(&mut s.status);
    }
    data
}

// frob:ticket 01MAE6WB9Q2NH6E6AWH8634YZV
/// The files the plan writes: the text edits and, when rows move, the lock files.
fn planned_files(edits: &[Planned], carry: &Carry) -> Vec<String> {
    let mut files: Vec<String> = edits.iter().map(|e| e.file.clone()).collect();
    if !carry.lock.is_empty() || !carry.approvals.is_empty() {
        files.push(gob_lock::file_name(frob_ack::PRODUCT));
    }
    if !carry.grimble.is_empty() {
        files.push(gob_lock::file_name("grimble"));
    }
    files
}

// frob:ticket 01MAE6WB9Q2NH6E6AWH8634YZV
/// The edits that put every text edit back, for a failed second commit.
pub(crate) fn reverted(edits: &[Planned]) -> Vec<Planned> {
    edits
        .iter()
        .map(|e| Planned {
            file: e.file.clone(),
            before: e.after.clone(),
            after: e.before.clone(),
            lines: Vec::new(),
        })
        .collect()
}

// frob:ticket 01MBB3Q0MAEM6EM9QT4MXDN8DA
/// A usage refusal that names the preview command.
pub(crate) fn usage(code: &str, message: String, remedy: &str, next: RemedyCommand) -> CliError {
    refusal(code, RefusalClass::UsageError, message, remedy, next)
}

// frob:ticket 01MBB3Q0MAEM6EM9QT4MXDN8DA
/// Write `edits`, or refuse that the plan went stale and nothing was written.
pub(crate) fn write_planned(
    root: &Path,
    edits: &[Planned],
    again: RemedyCommand,
) -> Result<(), CliError> {
    write_edits(root, edits).map_err(|e| {
        refusal(
            "E-REFACTOR-PLAN-STALE",
            RefusalClass::GuardNeedsAction,
            format!("{e}; nothing was written"),
            "print the plan again and review it",
            again,
        )
    })
}

// frob:ticket 01MBB3Q0MAEM6EM9QT4MXDN8DA
/// Refuse a failed rekey after the text edits: put the text and the approval rows `locks` back and say which held.
pub(crate) fn rekey_failed(
    root: &Path,
    edits: &[Planned],
    locks: &[gob_fs::Edit],
    why: &str,
    again: RemedyCommand,
) -> CliError {
    let lock_back = (!locks.is_empty()).then(|| {
        locks
            .iter()
            .rev()
            .all(|e| gob_fs::commit_atomic(&[crate::refactor_accept_rekey::undone(e)]).is_ok())
    });
    let back = write_edits(root, &reverted(edits));
    refusal(
        "E-REKEY-FAILED",
        RefusalClass::GuardNeedsAction,
        format!(
            "{why}; the text edits were {}{}",
            if back.is_ok() { "undone" } else { "NOT undone" },
            match lock_back {
                Some(true) => ", the approval rows too",
                Some(false) => ", the approval rows were NOT put back",
                None => "",
            }
        ),
        "print the plan again and review it",
        again,
    )
}

// frob:ticket 01MAE6WB9Q2NH6E6AWH8634YZV
/// Refuse a rekey: put the text edits and the move back, then name why nothing was written.
fn refuse_rekey(job: &Job<'_>, edits: &[Planned], why: &StageError) -> CliError {
    let (code, message, remedy) = match why {
        StageError::Digest(rows) => (
            "E-REKEY-DIGEST",
            format!(
                "the move would change the digests of {}; a lock row is never rewritten to hide that",
                rows.join(", ")
            ),
            "move the file with a plain `git mv`, then re-attest the rows with `frob ack`",
        ),
        StageError::Other(e) => (
            "E-REKEY-FAILED",
            e.clone(),
            "print the plan again and review it",
        ),
    };
    let text_back = write_edits(job.root, &reverted(edits));
    let moved_back = move_path(job.root, job.to, &job.target.path);
    refusal(
        code,
        RefusalClass::GuardNeedsAction,
        format!(
            "{message}; the move was {} and the text edits were {}",
            if moved_back.is_ok() {
                "undone"
            } else {
                "NOT undone"
            },
            if text_back.is_ok() {
                "undone"
            } else {
                "NOT undone"
            },
        ),
        remedy,
        preview(&job.target.path, job.to),
    )
}

// frob:ticket 01MAE6WB9Q2NH6E6AWH8634YZV
/// Mark each baseline key the check did not find at the new path as left for `frob baseline prune`.
fn settle_baseline(mut data: PlanData, staged: &Staged) -> PlanData {
    for m in staged.baseline.iter().filter(|m| m.new.is_none()) {
        let prefix = format!("{} {}", m.rule, m.old);
        for s in data
            .steps
            .iter_mut()
            .filter(|s| s.kind == "baseline" && s.note.starts_with(&prefix))
        {
            "manual".clone_into(&mut s.status);
            "manual".clone_into(&mut s.class);
            s.note = format!("{prefix}: no same finding at the new path; the old key is left");
            s.command = Some("frob baseline prune".to_owned());
        }
    }
    data
}

// frob:ticket 01MAE6WB9Q2NH6E6AWH8634YZV
/// Move the path, write every text edit all-or-nothing, then write the lock and baseline rekeys the same way; a failure puts everything back.
fn apply(
    ctx: &Context,
    job: &Job<'_>,
    edits: &[Planned],
    data: PlanData,
) -> Result<PlanData, CliError> {
    move_path(job.root, &job.target.path, job.to).map_err(CliError::internal)?;
    write_edits(job.root, edits).map_err(|e| undo_move(job.root, job.target, job.to, &e))?;
    let staged = stage(ctx, job).map_err(|e| refuse_rekey(job, edits, &e))?;
    gob_fs::commit_atomic(&staged.edits)
        .map_err(|e| refuse_rekey(job, edits, &StageError::Other(e.to_string())))?;
    Ok(mark_done(settle_baseline(data, &staged)))
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/frob/src/refactor_move.rs::replace_path
    #[test]
    fn a_path_is_replaced_only_where_it_stands_alone() {
        let (out, n) = replace_path(
            "// frob:tests src/a.rs::f src/a.rs.bak xsrc/a.rs",
            "src/a.rs",
            "src/b.rs",
            false,
        );
        assert_eq!(
            (out.as_str(), n),
            ("// frob:tests src/b.rs::f src/a.rs.bak xsrc/a.rs", 1)
        );
    }

    // frob:tests crates/frob/src/refactor_move.rs::replace_path
    #[test]
    fn a_directory_is_replaced_only_before_a_slash() {
        let (out, n) = replace_path("at \"src/x/a.rs::f\" src/xy/b.rs", "src/x", "lib/x", true);
        assert_eq!((out.as_str(), n), ("at \"lib/x/a.rs::f\" src/xy/b.rs", 1));
    }

    // frob:tests crates/frob/src/refactor_move.rs::mapped
    #[test]
    fn a_file_under_a_moved_directory_is_re_rooted() {
        let t = Target::parse("src/x/", Path::new("no-such-root")).expect("dir");
        assert_eq!(mapped("src/x/a.rs", &t, "lib/y"), "lib/y/a.rs");
        assert_eq!(mapped("src/xy/a.rs", &t, "lib/y"), "src/xy/a.rs");
    }

    // frob:tests crates/frob/src/refactor_move.rs::rewrite_lines
    #[test]
    fn a_clause_pin_rewrites_through_the_line_that_ends_it() {
        let body = "accept R\n  at \"a.rs::f\"\n  ticket=\"x\";\nowns \"a.rs\";\n";
        let pins = BTreeSet::from([(1, true)]);
        let (out, lines) = rewrite_lines(body, &pins, &|l| replace_path(l, "a.rs", "b.rs", false));
        assert_eq!(
            out,
            "accept R\n  at \"b.rs::f\"\n  ticket=\"x\";\nowns \"a.rs\";\n"
        );
        assert_eq!(lines, [2]);
    }
}
