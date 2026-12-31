//! `frob refactor rename SYMREF NEW [--apply] [--source-done]`: rename a symbol in place and rewrite the text pins that
//! name it (docs/design/shared/refactoring.md, slice R5). The editor renames the code; frob renames what frob pinned.
//! A symbol's own name is inside its `sig` digest, so with `--source-done` (or `--source`) a self-ack `[[symbol]]` lock row
//! is carried to the new symref with `sig` recomputed when its other four digests still match (`refactor_symbol_lock`);
//! any other row is a `reapprove` step. `frob:tests` and accept-at text is rewritten all-or-nothing, and with
//! `--source-done` baseline keys are replaced by the fingerprint of the same finding found by a full check of the renamed tree.

// frob:ticket 01MAJWJGXCN5EK8F00SPNPKR4S

use std::collections::{BTreeMap, BTreeSet};

use frob_ack::Inputs;
use gob_cli::clap::{ArgMatches, Command as ClapCommand};
use gob_cli::{CliError, Command, Context, Outcome, Payload, RefusalClass};
use gob_diagnostics::RemedyCommand;
use gob_rules::{Baseline, baseline_file_name};
use gob_symbols::{SymbolKind, Symref};
use schemars::JsonSchema;
use serde::Serialize;

use crate::pretty::PrettyExt;
use crate::refactor_accept_rekey::{self as accept, Approvals};
use crate::refactor_cmd::gather;
use crate::refactor_move::{
    Planned, Step, TEXT_KINDS, deferred, mark_applied, prose_rewritten, refusal, reverted,
    rewrite_lines, write_edits,
};
use crate::refactor_pins::{FOLLOWS, MANUAL, Pin, REAPPROVE, REWRITE};
use crate::refactor_rekey::{BaselineMove, Rekey, baseline_moves, live_subjects, rekeyed_baseline};
use crate::refactor_symbol_lock as symlock;
use crate::refactor_target::Target;
use crate::workspace::Located;

/// The schema id of `frob refactor rename --json` data.
pub const SCHEMA_ID: &str = "frob.refactor.rename/1";

/// Output of `frob refactor rename`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct RenameData {
    /// Always `frob.refactor.rename/1`.
    pub schema: String,
    /// The symref before the rename.
    pub symbol: String,
    /// The symref after the rename.
    pub new_symbol: String,
    /// True when the caller said the source is already renamed (`--source-done`).
    pub source_done: bool,
    /// True when `--source` also renames the definition and the resolved call sites in Rust source.
    pub source: bool,
    /// True once the plan was written.
    pub applied: bool,
    /// Digest over every input text the plan was built from; pass it back as `--plan-digest` to refuse a changed tree.
    pub plan_digest: String,
    /// Every step: text rewrites, reapprove rows, baseline rekeys and the pins left to a person.
    pub steps: Vec<Step>,
    /// Files written when applied; those that would be written otherwise.
    pub files: Vec<String>,
}

/// The flags of `refactor rename`, declared once.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct Args {
    #[arg(
        required = true,
        value_name = "SYMREF",
        help = "The symbol as path::name (a method as path::Type.name)"
    )]
    symref: String,
    #[arg(
        required = true,
        value_name = "NEW",
        help = "The new bare name (an identifier, no path and no dot)"
    )]
    new: String,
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
        help = "The source is already renamed (the new symbol resolves, the old does not): also rekey baseline keys"
    )]
    source_done: bool,
    #[arg(
        long,
        conflicts_with = "source_done",
        help = "Also rename the Rust definition and every call site the symbol index resolves with certainty; ambiguous sites, value references and imports are listed as manual steps"
    )]
    source: bool,
}

/// Use when you rename a function, type or method and want every frob text pin that names it rewritten (`frob:tests`, accept-at) and its lock rows listed to re-attest; prints the plan, `--apply` writes it; you rename the code in your editor (add `--source-done` afterwards to rekey baseline keys), then run `frob check`.
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "refactor rename",
    next = "check",
    topic = "refactor",
    example = "refactor rename crates/a/src/lib.rs::old_name new_name",
    product = "frob",
    idempotent = false,
    exits(ok, usage, refused, internal)
)]
pub struct RefactorRename {
    symref: String,
    new: String,
    apply: bool,
    plan_digest: Option<String>,
    source_done: bool,
    source: bool,
}

/// The command that previews a rename.
fn preview(symref: &str, new: &str) -> RemedyCommand {
    RemedyCommand::new("frob", "refactor rename")
        .arg(symref)
        .arg(new)
}

/// A usage refusal that names the preview command.
fn usage(code: &str, message: String, remedy: &str, next: RemedyCommand) -> CliError {
    refusal(code, RefusalClass::UsageError, message, remedy, next)
}

// frob:ticket 01MAJWJGXCN5EK8F00SPNPKR4S
/// `symref` with its last segment replaced by `new`; `None` for a symref that has no plain last name (a generic or impl-qualified one).
fn renamed_symref(symref: &str, new: &str) -> Option<String> {
    let (path, qual) = symref.split_once("::")?;
    if qual.contains(['[', ']', ':']) || qual.is_empty() {
        return None;
    }
    let head = qual.rfind('.').map_or(0, |i| i + 1);
    Some(format!("{path}::{}{new}", &qual[..head]))
}

// frob:ticket 01MAKA8Z01HSP32JCKCXQ7T7YH
/// The refusal for a bracketed symref whose renamed spelling is not certain.
fn qualified_refusal(why: String, symref: &str, new: &str) -> CliError {
    usage(
        "E-RENAME-QUALIFIED",
        why,
        "rename it in your editor, then run `frob refactor rename ... --apply --source-done`; only a function or method of a trait impl (`path::Type[Trait].method`) is renamed by pins",
        preview(symref, new),
    )
}

// frob:ticket 01MAKA8Z01HSP32JCKCXQ7T7YH
/// `segs` with every segment cut at its first `[` (the spelling the index gives a member that needs no qualifier).
pub(crate) fn compressed(segs: &[String]) -> Vec<String> {
    segs.iter()
        .map(|s| s.split_once('[').map_or(s.as_str(), |(b, _)| b).to_owned())
        .collect()
}

// frob:ticket 01MAKA8Z01HSP32JCKCXQ7T7YH
/// The symref after renaming `symref`, a member the index qualified by its trait impl (`path::Type[Trait].method`, spelled so only when two impls of the type share the name).
/// The qualifier disappears when the new name is free (`path::Type.new`), so the new spelling is the plain one unless a sibling of that name exists (then the refusal says so, since both would be respelled);
/// with `source_done` the one of the two spellings that resolves is taken. An impl block, a `[dupN]` copy and anything that is not a function or method are refused.
fn qualified_renamed(
    inputs: &Inputs,
    symref: &str,
    new: &str,
    source_done: bool,
) -> Result<String, CliError> {
    let refuse = |why: String| qualified_refusal(why, symref, new);
    let sym =
        Symref::parse(symref).map_err(|e| refuse(format!("`{symref}` is not a symref: {e}")))?;
    let segs = sym.segments();
    let n = segs.len();
    let owner_bracketed = n >= 2 && segs[n - 2].contains('[');
    if n < 2 || segs[n - 1].contains('[') || !owner_bracketed {
        return Err(refuse(format!(
            "`{symref}` is not a member of a trait impl spelled `path::Type[Trait].method` (an impl block or a `[dupN]` copy has no name to rename, and a copy's number follows the order of the file)"
        )));
    }
    if !source_done {
        let Some(rec) = inputs.graph.get(&sym) else {
            return Err(usage(
                "E-RENAME-MISSING",
                format!("`{symref}` does not resolve to a symbol"),
                "name an existing symbol as path::name; `frob refactor list PATH` shows the pins of a file",
                RemedyCommand::new("frob", "refactor list").arg(symref),
            ));
        };
        if !matches!(rec.kind, SymbolKind::Function | SymbolKind::Method) {
            return Err(refuse(format!(
                "`{symref}` is not a function or method (it is a {:?})",
                rec.kind
            )));
        }
    }
    let spell = |segs: Vec<String>| Symref::symbol(sym.path(), segs).to_string();
    let mut qualified = segs[..n - 1].to_vec();
    qualified.push(new.to_owned());
    let mut plain = compressed(&segs[..n - 1]);
    plain.push(new.to_owned());
    let (qualified, plain_text) = (spell(qualified), spell(plain.clone()));
    if source_done {
        return match (exists(inputs, &plain_text), exists(inputs, &qualified)) {
            (true | false, false) => Ok(plain_text),
            (false, true) => Ok(qualified),
            (true, true) => Err(refuse(format!(
                "both `{plain_text}` and `{qualified}` resolve, so which one is the renamed `{symref}` is a guess"
            ))),
        };
    }
    let sibling = inputs.graph.records().find(|r| {
        r.symref.path() == sym.path()
            && r.symref.segments().len() == plain.len()
            && compressed(r.symref.segments()) == plain
    });
    if let Some(other) = sibling {
        return Err(refuse(format!(
            "`{}` already has the name `{new}` in a sibling impl of the type, so renaming `{symref}` would respell both symbols",
            other.symref
        )));
    }
    Ok(plain_text)
}

// frob:ticket 01MAKA8Z01HSP32JCKCXQ7T7YH
/// The `manual` step of a trait-impl member: its name is the trait's, so the trait and every other impl are the editor's to rename.
fn trait_step(qualified: bool, target: &Target) -> Vec<Step> {
    if !qualified {
        return Vec::new();
    }
    vec![Step {
        class: "manual".to_owned(),
        kind: "trait".to_owned(),
        file: target.path.clone(),
        line: None,
        status: "manual".to_owned(),
        note: format!(
            "`{}` is a member of a trait impl: frob rewrites its pins only; rename the method in the trait and in every impl in your editor",
            target.text
        ),
        command: Some("cargo check".to_owned()),
    }]
}

/// True when `new` is a plain identifier.
fn is_ident(new: &str) -> bool {
    let mut chars = new.chars();
    chars.next().is_some_and(|c| c.is_alphabetic() || c == '_')
        && chars.all(|c| c.is_alphanumeric() || c == '_')
}

/// True when `c` may continue a path component.
fn path_char(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | '/')
}

// frob:ticket 01MAJWJGXCN5EK8F00SPNPKR4S
/// `line` with every standalone mention of the symref `old` (or a member of it, `old.child`) replaced by `new`.
pub(crate) fn replace_symref(line: &str, old: &str, new: &str) -> (String, usize) {
    let mut out = String::with_capacity(line.len());
    let (mut rest, mut count) = (line, 0);
    while let Some(i) = rest.find(old) {
        let (head, tail) = (&rest[..i], &rest[i + old.len()..]);
        let left_ok = head.chars().next_back().is_none_or(|c| !path_char(c));
        let right_ok = tail
            .chars()
            .next()
            .is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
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

/// True when `symref` is a symbol of the graph, spelled exactly.
pub(crate) fn exists(inputs: &Inputs, symref: &str) -> bool {
    Symref::parse(symref).is_ok_and(|s| inputs.graph.get(&s).is_some())
}

// frob:ticket 01MAJWJGXCN5EK8F00SPNPKR4S
/// The refusals before anything is planned: the old symbol and the new name must be in the state the flags say.
fn check_symbols(
    inputs: &Inputs,
    old: &str,
    new_symref: &str,
    source_done: bool,
) -> Result<(), CliError> {
    let again = preview(
        old,
        new_symref.rsplit(['.', ':']).next().unwrap_or(new_symref),
    );
    let (old_there, new_there) = (exists(inputs, old), exists(inputs, new_symref));
    if let Err(gob_symbols::ResolveError::Ambiguous(c)) = inputs.graph.resolve(old)
        && !old_there
    {
        let names: Vec<String> = c.iter().map(ToString::to_string).collect();
        return Err(usage(
            "E-RENAME-AMBIGUOUS",
            format!("`{old}` matches several symbols: {}", names.join(", ")),
            "spell the full symref of the one to rename",
            RemedyCommand::new("frob", "refactor list").arg(c[0].to_string()),
        ));
    }
    if source_done {
        if old_there {
            return Err(usage(
                "E-RENAME-SOURCE",
                format!("`{old}` still resolves; the source is not renamed yet"),
                "rename the symbol in your editor first, or drop --source-done",
                again,
            ));
        }
        if !new_there {
            return Err(usage(
                "E-RENAME-SOURCE",
                format!(
                    "`{new_symref}` does not resolve; --source-done needs the renamed source in place"
                ),
                "rename the symbol in your editor first, or drop --source-done",
                again,
            ));
        }
        return Ok(());
    }
    if !old_there {
        return Err(usage(
            "E-RENAME-MISSING",
            format!("`{old}` does not resolve to a symbol"),
            "name an existing symbol as path::name; `frob refactor list PATH` shows the pins of a file",
            RemedyCommand::new("frob", "refactor list").arg(old),
        ));
    }
    if new_there {
        return Err(usage(
            "E-RENAME-EXISTS",
            format!("`{new_symref}` already exists"),
            "pick a name that is free in that scope",
            again,
        ));
    }
    Ok(())
}

/// The text edits of every rewritable pin, grouped per file.
pub(crate) fn plan_edits(
    root: &std::path::Path,
    pins: &[Pin],
    old: &str,
    new: &str,
) -> Vec<Planned> {
    plan_edits_over(root, pins, old, new, &BTreeMap::new())
}

// frob:ticket 01MAKA8XFT1P2AZ8DTBFRZVS3D
/// [`plan_edits`] on top of `source`, the texts of files whose source `--source` already edited (line numbers are unchanged by those edits); a file with only source edits is planned too.
pub(crate) fn plan_edits_over(
    root: &std::path::Path,
    pins: &[Pin],
    old: &str,
    new: &str,
    source: &BTreeMap<String, String>,
) -> Vec<Planned> {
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
    for file in source.keys() {
        by_file.entry(file).or_default();
    }
    let mut out = Vec::new();
    for (file, lines) in by_file {
        let Ok(before) = std::fs::read_to_string(root.join(file)) else {
            continue;
        };
        let base = source.get(file).unwrap_or(&before);
        let (after, changed) = rewrite_lines(base, &lines, &|l| replace_symref(l, old, new));
        if after != before {
            out.push(Planned {
                file: file.to_owned(),
                before,
                after,
                lines: changed,
            });
        }
    }
    out
}

// frob:ticket 01MAJWJGXCN5EK8F00SPNPKR4S
/// With `--source-done` the old key no longer resolves, so a pin that would read `manual` for that reason is judged by its new spelling.
pub(crate) fn settle_pins(
    inputs: &Inputs,
    pins: &mut [Pin],
    old: &str,
    new: &str,
    source_done: bool,
) {
    if !source_done {
        return;
    }
    for p in pins.iter_mut().filter(|p| p.effect == MANUAL) {
        let respelled = replace_symref(&p.key, old, new).0;
        if !matches!(p.kind.as_str(), "frob:tests" | "lock") || !exists(inputs, &respelled) {
            continue;
        }
        if p.kind == "frob:tests" {
            REWRITE.clone_into(&mut p.effect);
        } else {
            REAPPROVE.clone_into(&mut p.effect);
        }
    }
}

// frob:ticket 01MAKA8XFT1P2AZ8DTBFRZVS3D
// frob:ticket 01MAKA8XZA1X8J3EDM8DATBMRE
// frob:ticket 01MAKA8YF4ZV0PB5DGKTT49G9Z
/// The digest over what the plan was built from: both names and every before and after text.
pub(crate) fn digest(old: &str, new: &str, edits: &[Planned], pins: &[Pin]) -> String {
    let mut h = blake3::Hasher::new();
    for part in [old, new] {
        h.update(part.as_bytes());
        h.update(&[0]);
    }
    for e in edits {
        h.update(e.file.as_bytes());
        h.update(&[0]);
        h.update(e.before.as_bytes());
        h.update(&[0]);
        h.update(e.after.as_bytes());
        h.update(&[0]);
    }
    for p in pins
        .iter()
        .filter(|p| matches!(p.kind.as_str(), "lock" | "baseline" | "approval"))
    {
        h.update(p.key.as_bytes());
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

/// One planned step of a kind this verb does itself.
fn step(class: &str, kind: &str, file: &str, line: Option<u32>, note: String) -> Step {
    Step {
        class: class.to_owned(),
        kind: kind.to_owned(),
        file: file.to_owned(),
        line,
        status: "planned".to_owned(),
        note,
        command: None,
    }
}

// frob:ticket 01MAJWJGXCN5EK8F00SPNPKR4S
/// A lock row of the old name: the signature digest holds the name, so the new symbol needs a fresh ack.
fn reapprove_step(pin: &Pin, old: &str, new: &str, why: &str) -> Step {
    let new_key = replace_symref(&pin.key, old, new).0;
    Step {
        class: REAPPROVE.to_owned(),
        kind: "lock".to_owned(),
        file: pin.file.clone(),
        line: None,
        status: "deferred".to_owned(),
        note: format!(
            "`{}` -> `{new_key}`: {why}; the old row is orphaned until removed",
            pin.key
        ),
        command: Some(format!("frob ack {new_key} --reason \"<why>\"")),
    }
}

/// A baseline key that names the symbol: rekeyed at `--apply --source-done` when a full check finds the same finding.
fn baseline_step(pin: &Pin, source_done: bool, again: &RemedyCommand) -> Step {
    let mut s = step(
        "rekey",
        "baseline",
        &pin.file,
        None,
        format!(
            "{}: replaced by the same finding's fingerprint under the new name when a full check finds it, else left",
            pin.key
        ),
    );
    if !source_done {
        "deferred".clone_into(&mut s.status);
        s.command = Some(again.clone().switch("apply").switch("source-done").render());
    }
    s
}

// frob:ticket 01MAJWJGXCN5EK8F00SPNPKR4S
// frob:ticket 01MAKA8XZA1X8J3EDM8DATBMRE
/// The plan's steps: one rewrite per edited line, one reapprove per lock row, the baseline keys, then every pin left to a person.
pub(crate) fn plan_steps(
    edits: &[Planned],
    pins: &[Pin],
    names: (&str, &str),
    source_done: bool,
    again: &RemedyCommand,
    why: &str,
) -> Vec<Step> {
    let (old, new) = names;
    let mut steps = Vec::new();
    for e in edits {
        for &line in &e.lines {
            steps.push(step(
                "rewrite",
                "text",
                &e.file,
                Some(line),
                format!("replace `{old}` with `{new}`"),
            ));
        }
    }
    let lock = |p: &&Pin| p.kind == "lock" && p.effect == REAPPROVE;
    steps.extend(
        pins.iter()
            .filter(lock)
            .map(|p| reapprove_step(p, old, new, why)),
    );
    steps.extend(
        pins.iter()
            .filter(|p| p.kind == "baseline")
            .map(|p| baseline_step(p, source_done, again)),
    );
    steps.extend(
        pins.iter()
            .filter(|p| p.effect != "follows" && p.effect != FOLLOWS)
            .filter(|p| !(p.effect == REWRITE && TEXT_KINDS.contains(&p.kind.as_str())))
            .filter(|p| p.kind != "baseline" && !lock(p))
            .filter(|p| !prose_rewritten(p, edits))
            .map(deferred),
    );
    steps
}

// frob:ticket 01MAKA8XFT1P2AZ8DTBFRZVS3D
/// The rendered plan: one line per step, then what to run next.
fn render(data: &RenameData) -> Vec<String> {
    let verb = if data.applied { "applied" } else { "plan" };
    let mut rows = vec![format!(
        "{verb}: rename {} -> {}",
        data.symbol, data.new_symbol
    )];
    for s in &data.steps {
        let at = s
            .line
            .map_or_else(|| s.file.clone(), |l| format!("{}:{l}", s.file));
        rows.push(format!("{:<9} {:<9} {at}  {}", s.status, s.class, s.note));
        if let Some(c) = &s.command {
            rows.push(format!("          run: {c}"));
        }
    }
    rows.push(if !data.applied {
        format!(
            "next: frob refactor rename {} {} --apply --plan-digest {}{}",
            data.symbol,
            data.new_symbol.rsplit(['.', ':']).next().unwrap_or(""),
            data.plan_digest,
            if data.source_done {
                " --source-done"
            } else if data.source {
                " --source"
            } else {
                ""
            }
        )
    } else if data.source {
        "next: cargo check and fix the manual steps above, then `frob refactor rename ... --apply --source-done` to rekey baseline keys, then frob check".to_owned()
    } else if data.source_done {
        "next: cargo check, then frob check; run the deferred commands above".to_owned()
    } else {
        "next: rename the symbol in your editor, then `frob refactor rename ... --apply --source-done` to rekey baseline keys, then cargo check and frob check".to_owned()
    });
    rows
}

// frob:ticket 01MB6SF7NPGYQ66RVWZSGZ4KX7
/// Mark the baseline step of each key that has no same finding under the new name as manual, the old key left.
fn mark_unmatched(steps: &mut [Step], moves: &[BaselineMove]) {
    for m in moves.iter().filter(|m| m.new.is_none()) {
        let prefix = format!("{} {}", m.rule, m.old);
        for s in steps
            .iter_mut()
            .filter(|s| s.kind == "baseline" && s.note.starts_with(&prefix))
        {
            "manual".clone_into(&mut s.status);
            "manual".clone_into(&mut s.class);
            s.note = format!("{prefix}: no same finding under the new name; the old key is left");
            s.command = Some("frob baseline prune".to_owned());
        }
    }
}

// frob:ticket 01MB6SF7NPGYQ66RVWZSGZ4KX7
/// Write the baseline with the moved keys rekeyed in one atomic commit.
fn write_rekeyed(
    root: &std::path::Path,
    baseline: &Baseline,
    moves: &[BaselineMove],
    relocate: &dyn Fn(&str) -> String,
) -> Result<(), String> {
    let path = root.join(baseline_file_name(root));
    let before = gob_fs::read_optional(&path).map_err(|e| e.to_string())?;
    let after = rekeyed_baseline(baseline, moves, relocate).render();
    gob_fs::commit_atomic(&[gob_fs::Edit {
        path,
        before,
        after,
    }])
    .map_err(|e| e.to_string())
}

// frob:ticket 01MAJWJGXCN5EK8F00SPNPKR4S
// frob:ticket 01MB6SF7NPGYQ66RVWZSGZ4KX7
/// Replace the baseline keys that name `old` by the same findings' fingerprints under `new`, one atomic write; marks each key found.
pub(crate) fn rekey_baseline(
    ctx: &Context,
    root: &std::path::Path,
    old: &str,
    new: &str,
    steps: &mut [Step],
) -> Result<(), String> {
    let Ok(baseline) = Baseline::load(root) else {
        return Ok(());
    };
    let probe = Target {
        text: old.to_owned(),
        path: old.to_owned(),
        is_symref: true,
        is_dir: false,
    };
    let relocate = |s: &str| replace_symref(s, old, new).0;
    if baseline_moves(&baseline, &probe, &[], &relocate).is_empty() {
        return Ok(());
    }
    let report = crate::baseline_cmd::full_run(ctx, root).map_err(|e| e.to_string())?;
    let findings: Vec<_> = report
        .findings
        .iter()
        .chain(report.suppressed.iter().map(|(f, _)| f))
        .cloned()
        .collect();
    let moves = baseline_moves(&baseline, &probe, &live_subjects(&findings), &relocate);
    mark_unmatched(steps, &moves);
    if moves.iter().all(|m| m.new.is_none()) {
        return Ok(());
    }
    write_rekeyed(root, &baseline, &moves, &relocate)
}

// frob:ticket 01MAJWJGXCN5EK8F00SPNPKR4S
// frob:ticket 01MAKA8YF4ZV0PB5DGKTT49G9Z
// frob:ticket 01MAMF8M29C4YJZQ61KTMJKXNE
/// Write every text edit all-or-nothing, then the approval and symbol-row rekeys and the baseline rekey; a failure after the text puts every earlier write back.
fn apply(
    ctx: &Context,
    root: &std::path::Path,
    edits: &[Planned],
    carry: (&Approvals, &[Rekey]),
    mut data: RenameData,
) -> Result<RenameData, CliError> {
    let (ap, lock_rows) = carry;
    let again = || {
        preview(
            &data.symbol,
            data.new_symbol.rsplit(['.', ':']).next().unwrap_or(""),
        )
    };
    write_edits(root, edits).map_err(|e| {
        refusal(
            "E-REFACTOR-PLAN-STALE",
            RefusalClass::GuardNeedsAction,
            format!("{e}; nothing was written"),
            "print the plan again and review it",
            again(),
        )
    })?;
    let fail = |why: String, locks: Vec<gob_fs::Edit>| {
        let lock_back = (!locks.is_empty()).then(|| {
            locks
                .iter()
                .rev()
                .all(|e| gob_fs::commit_atomic(&[accept::undone(e)]).is_ok())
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
            again(),
        )
    };
    let mut locks: Vec<gob_fs::Edit> = Vec::new();
    if data.source || data.source_done {
        locks.extend(
            accept::commit(root, ap, &mut data.steps).map_err(|why| fail(why, Vec::new()))?,
        );
        let reason = format!("frob refactor rename {} {}", data.symbol, data.new_symbol);
        match symlock::commit(root, lock_rows, true, &reason, &mut data.steps) {
            Ok(edit) => locks.extend(edit),
            Err(why) => return Err(fail(why, locks)),
        }
    }
    if data.source_done {
        let (old, new) = (data.symbol.clone(), data.new_symbol.clone());
        if let Err(why) = rekey_baseline(ctx, root, &old, &new, &mut data.steps) {
            return Err(fail(why, locks));
        }
    }
    mark_applied(&mut data.applied, &mut data.steps);
    Ok(data)
}

impl Command for RefactorRename {
    type Data = RenameData;

    fn configure(cmd: ClapCommand) -> ClapCommand {
        gob_cli::augment::<Args>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<Args>(m)?;
        Ok(Self {
            symref: a.symref,
            new: a.new,
            apply: a.apply,
            plan_digest: a.plan_digest,
            source_done: a.source_done,
            source: a.source,
        })
    }

    // frob:ticket 01MAJWJGXCN5EK8F00SPNPKR4S
    // frob:ticket 01MAKA8ZH3PHQ28AT7H05E6Z64
    // frob:ticket 01MAMF8M29C4YJZQ61KTMJKXNE
    // frob:ticket 01MAKA8XFT1P2AZ8DTBFRZVS3D
    // frob:ticket 01MAKA8YF4ZV0PB5DGKTT49G9Z
    // frob:ticket 01MAKA8Z01HSP32JCKCXQ7T7YH
    #[allow(clippy::too_many_lines)] // one linear plan, judge and write flow
    fn run(&self, ctx: &Context) -> Outcome<RenameData> {
        let (_, root) = Located::discover(&ctx.cwd).into_repo()?;
        let example = || RemedyCommand::new("frob", "refactor list").arg("crates/a/src/lib.rs");
        let target = Target::parse(&self.symref, &root).map_err(|_| {
            usage(
                "E-REFACTOR-TARGET",
                format!("`{}` is not a repo-relative symbol", self.symref),
                "pass path::name; to move a file or directory use `frob refactor move`",
                example(),
            )
        })?;
        let inputs = Inputs::collect(&root)?;
        let qualified = target.is_symref && target.text.contains('[');
        let spelled = if qualified {
            if !is_ident(&self.new) {
                return Err(usage(
                    "E-RENAME-NAME",
                    format!(
                        "`{}` is not a new bare identifier for `{}`",
                        self.new, target.text
                    ),
                    "pass a different name made of letters, digits and underscores, with no path and no dot",
                    preview(&target.text, "new_name"),
                ));
            }
            Some(qualified_renamed(
                &inputs,
                &target.text,
                &self.new,
                self.source_done,
            )?)
        } else {
            renamed_symref(&target.text, &self.new).filter(|_| target.is_symref)
        };
        let Some(new_symref) = spelled else {
            return Err(usage(
                "E-REFACTOR-TARGET",
                format!(
                    "`{}` is not a plain `path::name` or `path::Type.name` symbol",
                    self.symref
                ),
                "pass path::name; to move a file or directory use `frob refactor move`",
                example(),
            ));
        };
        if !is_ident(&self.new) || new_symref == target.text {
            return Err(usage(
                "E-RENAME-NAME",
                format!(
                    "`{}` is not a new bare identifier for `{}`",
                    self.new, target.text
                ),
                "pass a different name made of letters, digits and underscores, with no path and no dot",
                preview(&target.text, "new_name"),
            ));
        }
        check_symbols(&inputs, &target.text, &new_symref, self.source_done)?;
        let (mut pins, _) = gather(ctx, &root, &target)?;
        settle_pins(
            &inputs,
            &mut pins,
            &target.text,
            &new_symref,
            self.source_done,
        );
        let pin_edits = plan_edits(&root, &pins, &target.text, &new_symref);
        let lock =
            gob_lock::LockFile::load(&crate::refactor_rekey::lock_path(&root)).unwrap_or_default();
        let ap = accept::collect(&inputs, &lock, (&target.text, &new_symref), true);
        let lock_rows = symlock::plan_rows(&lock, &target.text, &new_symref, true);
        let verifiable = self.source || self.source_done;
        let source = if self.source {
            Some(crate::refactor_source::plan(
                &root,
                &inputs,
                &target.text,
                &self.new,
                &preview(&target.text, &self.new).switch("source"),
            )?)
        } else {
            None
        };
        let edits = source.as_ref().map_or_else(
            || pin_edits.clone(),
            |s| plan_edits_over(&root, &pins, &target.text, &new_symref, &s.texts),
        );
        let plan_digest = digest(&target.text, &new_symref, &edits, &pins);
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
                preview(&target.text, &self.new),
            ));
        }
        let again = preview(&target.text, &self.new)
            .switch("apply")
            .switch("source-done")
            .render();
        pins.retain(|p| !(p.kind == "approval" && ap.old_subjects().any(|o| o == p.key)));
        pins.retain(|p| !(p.kind == "lock" && lock_rows.iter().any(|r| r.old == p.key)));
        let data = RenameData {
            schema: SCHEMA_ID.to_owned(),
            symbol: target.text.clone(),
            new_symbol: new_symref.clone(),
            source_done: self.source_done,
            source: self.source,
            applied: false,
            plan_digest,
            steps: [
                plan_steps(
                &pin_edits,
                &pins,
                (&target.text, &new_symref),
                self.source_done,
                &preview(&target.text, &self.new),
                "the symbol's name is in its `sig` digest, so the renamed row is a fresh attestation",
                ),
                accept::steps(&ap, verifiable, &again),
                symlock::steps(&lock_rows, verifiable, &again),
                accept::stale_file_steps(&lock, &edits),
                source.map(|s| s.steps).unwrap_or_default(),
                trait_step(qualified, &target),
            ]
            .concat(),
            files: edits.iter().map(|e| e.file.clone()).collect(),
        };
        let data = if self.apply {
            let lock_name = gob_lock::file_name(frob_ack::PRODUCT);
            let mut written = vec![crate::refactor_lease::Written {
                path: &target.path,
                is_dir: false,
            }];
            if !(ap.is_empty() && lock_rows.is_empty()) && verifiable {
                written.push(crate::refactor_lease::Written {
                    path: &lock_name,
                    is_dir: false,
                });
            }
            if self.source {
                written.extend(edits.iter().map(|e| crate::refactor_lease::Written {
                    path: &e.file,
                    is_dir: false,
                }));
            }
            crate::refactor_lease::require_lease(ctx, &root, &written)?;
            apply(ctx, &root, &edits, (&ap, &lock_rows), data)?
        } else {
            data
        };
        tracing::info!(symbol = %data.symbol, new = %data.new_symbol, applied = data.applied, "refactor rename");
        let rows = render(&data);
        let next = if data.applied {
            RemedyCommand::new("frob", "check")
        } else {
            let p = preview(&data.symbol, &self.new)
                .switch("apply")
                .flag("plan-digest", data.plan_digest.clone());
            if data.source_done {
                p.switch("source-done")
            } else if data.source {
                p.switch("source")
            } else {
                p
            }
        };
        Ok(Payload::new(data).with_pretty(rows).with_next(next))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/frob/src/refactor_rename.rs::renamed_symref
    #[test]
    fn only_the_last_segment_is_replaced_and_generic_forms_are_refused() {
        assert_eq!(
            renamed_symref("src/a.rs::f", "g").as_deref(),
            Some("src/a.rs::g")
        );
        assert_eq!(
            renamed_symref("src/a.rs::T.new", "make").as_deref(),
            Some("src/a.rs::T.make")
        );
        assert_eq!(renamed_symref("src/a.rs::impl[X for T].f", "g"), None);
        assert_eq!(renamed_symref("src/a.rs", "g"), None);
    }

    // frob:tests crates/frob/src/refactor_rename.rs::replace_symref
    #[test]
    fn a_symref_is_replaced_with_its_members_and_never_inside_a_longer_name() {
        let (out, n) = replace_symref(
            "// frob:tests src/a.rs::T src/a.rs::T.new src/a.rs::Tx x/src/a.rs::T",
            "src/a.rs::T",
            "src/a.rs::U",
        );
        assert_eq!(
            (out.as_str(), n),
            (
                "// frob:tests src/a.rs::U src/a.rs::U.new src/a.rs::Tx x/src/a.rs::T",
                2
            )
        );
    }

    // frob:tests crates/frob/src/refactor_rename.rs::is_ident
    #[test]
    fn a_new_name_is_a_bare_identifier() {
        assert!(is_ident("new_name2") && is_ident("_x"));
        assert!(!is_ident("") && !is_ident("a.b") && !is_ident("a::b") && !is_ident("1a"));
    }
}
