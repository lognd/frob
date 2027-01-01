//! `frob refactor move SYMREF... TO_FILE [--apply] [--source-done]`: the symbol form of `move`
//! (docs/design/shared/refactoring.md, slice R5). The symbols keep their names and change their file, so their symrefs change.
//! A symbol is a free item (`path::name`) or a method of an inherent impl (`path::Type.method`); several may move in one plan.
//! Like `rename`, frob moves what frob pinned and the editor moves the code: `frob:tests` and accept-at text is
//! rewritten all-or-nothing, lock rows are re-keyed with `--source-done` when every digest still matches (else `reapprove`), owner, capability and Cargo changes are
//! `manual`, and with `--source-done` baseline keys follow the symbols.

// frob:ticket 01MAJWJH9NY23V3F13HVAKG1VN

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use frob_ack::Inputs;
use gob_cli::{CliError, Context, RefusalClass};
use gob_diagnostics::RemedyCommand;
use gob_symbols::{SymbolKind, Symref};

use crate::refactor_accept_rekey::{self as accept, Approvals};
use crate::refactor_cmd::gather_with;
use crate::refactor_move::{
    PlanData, Planned, SCHEMA_ID, Step, SymbolMove, mark_applied, refusal, reverted, write_edits,
};
use crate::refactor_pins::Pin;
use crate::refactor_rekey::{LockPlan, Rekey};
use crate::refactor_rename::{
    compressed, exists, plan_edits_over, plan_steps, rekey_baseline, settle_pins,
};
use crate::refactor_symbol_lock as symlock;
use crate::refactor_target::Target;

/// The command that previews a symbol move of every source in `froms`.
fn preview_all<'a>(froms: impl IntoIterator<Item = &'a str>, to_file: &str) -> RemedyCommand {
    froms
        .into_iter()
        .fold(
            RemedyCommand::new("frob", "refactor move"),
            RemedyCommand::arg,
        )
        .arg(to_file)
}

/// A usage refusal that names the preview command.
fn usage(code: &str, message: String, remedy: &str, next: RemedyCommand) -> CliError {
    refusal(code, RefusalClass::UsageError, message, remedy, next)
}

// frob:ticket 01MAJWJH9NY23V3F13HVAKG1VN
// frob:ticket 01MAKF7SQZ942CJ6HB7281TSBF
/// The symref after the move (`to_file::qual`), or `None` for a symref that is not a plain `path::name` or `path::Type.method`.
pub(crate) fn moved_symref(symref: &str, to_file: &str) -> Option<String> {
    let (_, qual) = symref.split_once("::")?;
    if qual.is_empty() || qual.contains(['[', ']', ':']) {
        return None;
    }
    let mut parts = qual.split('.');
    let plain = parts.by_ref().take(2).all(|p| !p.is_empty()) && parts.next().is_none();
    plain.then(|| format!("{to_file}::{qual}"))
}

// frob:ticket 01MAKF7SQZ942CJ6HB7281TSBF
/// True when `a` is `b` or one of its members (`b.child`), or the other way round.
fn overlaps(a: &str, b: &str) -> bool {
    let inside = |x: &str, y: &str| x == y || x.strip_prefix(y).is_some_and(|r| r.starts_with('.'));
    inside(a, b) || inside(b, a)
}

// frob:ticket 01MAKF7SQZ942CJ6HB7281TSBF
// frob:ticket 01MAKA8Z01HSP32JCKCXQ7T7YH
/// The refusal for a member (`path::Type.name`) the index cannot show to be a method of an inherent impl.
fn check_member(inputs: &Inputs, symref: &str, again: &RemedyCommand) -> Result<(), CliError> {
    if !symref
        .split_once("::")
        .is_some_and(|(_, q)| q.contains('.'))
    {
        return Ok(());
    }
    let Some(rec) = Symref::parse(symref)
        .ok()
        .and_then(|s| inputs.graph.get(&s))
    else {
        return Ok(());
    };
    let in_impl = rec
        .parent
        .as_ref()
        .and_then(|p| inputs.graph.get(p))
        .is_some_and(|p| p.kind == SymbolKind::Impl);
    if rec.kind == SymbolKind::Method && rec.implements.is_none() && in_impl {
        return Ok(());
    }
    Err(usage(
        "E-MOVE-SYMBOL-MEMBER",
        format!(
            "`{symref}` is not a method of an inherent impl (a trait or trait-impl member, a variant or a module member)"
        ),
        "only `path::Type.method` of an inherent impl moves by itself; move the owning type, or rename in place with `frob refactor rename`",
        again.clone(),
    ))
}

// frob:ticket 01MAKA8Z01HSP32JCKCXQ7T7YH
/// The refusal for a bracketed symref whose move is not certain; `next` is the symref the breadcrumb previews.
fn qualified_refusal(why: String, next: &str, to_file: &str) -> CliError {
    usage(
        "E-MOVE-SYMBOL-QUALIFIED",
        why,
        "a bracketed symref moves only as a whole impl block (`path::Type[Trait]` or `path::Type[impl]`); move the code in your editor, then run the move with `--apply --source-done`",
        preview_all([next], to_file),
    )
}

// frob:ticket 01MAKA8Z01HSP32JCKCXQ7T7YH
/// What moving the impl block `from` (`path::Type[Trait]`, `path::Type[impl]`) moves: the block and each member as `(old, new, is_member)`.
/// The members of a block are spelled `Type.method` (they change file with it), so each one is a symbol of the plan.
/// Anything that would respell a symbol the plan does not name is refused: a member of a trait impl moved alone, a `[dupN]` copy, a block with a twin
/// in its file, a member that is itself qualified or a copy, and a member whose name another impl of the type already has in the destination.
/// With `source_done` the members are those of the block now in the destination.
fn impl_block_moves(
    inputs: &Inputs,
    from: &Target,
    to_file: &str,
    source_done: bool,
) -> Result<Vec<(String, String, bool)>, CliError> {
    let refuse = |why: String| qualified_refusal(why, &from.text, to_file);
    let sym = Symref::parse(&from.text)
        .map_err(|e| refuse(format!("`{}` is not a symref: {e}", from.text)))?;
    let segs = sym.segments().to_vec();
    if segs.len() == 2 && segs[0].contains('[') && !segs[1].contains('[') {
        let owner = Symref::symbol(sym.path(), vec![segs[0].clone()]).to_string();
        return Err(qualified_refusal(
            format!(
                "`{}` is a member of a trait impl, which cannot be moved without its impl block; move `{owner}`",
                from.text
            ),
            &owner,
            to_file,
        ));
    }
    if segs.len() != 1 || !segs[0].ends_with(']') || segs[0].contains("[dup") {
        return Err(refuse(format!(
            "`{}` is not an impl block spelled `path::Type[Trait]` or `path::Type[impl]` (a `[dupN]` copy is numbered by the order of the file, so moving it would respell its neighbours)",
            from.text
        )));
    }
    let new_sym = Symref::symbol(to_file, segs.clone());
    let block = (from.text.clone(), new_sym.to_string(), false);
    let (here, there) = if source_done {
        (new_sym.clone(), sym.clone())
    } else {
        (sym.clone(), new_sym.clone())
    };
    if (!source_done && inputs.graph.get(&there).is_some()) || inputs.graph.get(&here).is_none() {
        return Ok(vec![block]); // the plain checks name the missing or existing symbol
    }
    if inputs
        .graph
        .get(&here)
        .is_some_and(|r| r.kind != SymbolKind::Impl)
    {
        return Err(refuse(format!("`{here}` is not an impl block")));
    }
    if !source_done {
        let twin = Symref::symbol(sym.path(), vec![format!("{}[dup2]", segs[0])]);
        if inputs.graph.get(&twin).is_some() {
            return Err(refuse(format!(
                "`{twin}` is another impl block with the same spelling, so moving this one would respell it"
            )));
        }
    }
    let mut out = vec![block];
    for r in inputs
        .graph
        .records()
        .filter(|r| r.parent.as_ref() == Some(&here))
    {
        let ms = r.symref.segments();
        if !source_done && ms.iter().any(|m| m.contains('[')) {
            return Err(refuse(format!(
                "`{}` is qualified or a copy (another impl of the type has a member of that name), so moving this block would respell its sibling",
                r.symref
            )));
        }
        let (old, new) = if source_done {
            (
                Symref::symbol(sym.path(), compressed(ms)).to_string(),
                r.symref.to_string(),
            )
        } else {
            (
                r.symref.to_string(),
                Symref::symbol(to_file, ms.to_vec()).to_string(),
            )
        };
        if !source_done && !exists(inputs, &new) {
            let plain = compressed(ms);
            let sibling = inputs
                .graph
                .records()
                .find(|d| d.symref.path() == to_file && compressed(d.symref.segments()) == plain);
            if let Some(d) = sibling {
                return Err(refuse(format!(
                    "`{}` is in the destination and has the name of `{old}`, so the moved member would respell it",
                    d.symref
                )));
            }
        }
        out.push((old, new, true));
    }
    Ok(out)
}

// frob:ticket 01MAJWJH9NY23V3F13HVAKG1VN
/// The directory of the nearest `Cargo.toml` at or above `file`'s directory, relative to `root`; empty when there is none.
fn crate_dir(root: &Path, file: &str) -> String {
    let mut dir = Path::new(file).parent();
    while let Some(d) = dir {
        if root.join(d).join("Cargo.toml").is_file() {
            return gob_path::forward_slashes(d);
        }
        dir = d.parent().filter(|p| !d.as_os_str().is_empty() && p != &d);
    }
    String::new()
}

// frob:ticket 01MAJWJH9NY23V3F13HVAKG1VN
// frob:ticket 01MAKF7SQZ942CJ6HB7281TSBF
/// The refusals before anything is planned: the symbol, its new key and the destination must be in the state the flags say.
fn check_symbols(
    inputs: &Inputs,
    names: (&str, &str),
    again: &RemedyCommand,
    source_done: bool,
    whole_impl: bool,
) -> Result<(), CliError> {
    let (old, new) = names;
    let again = again.clone();
    if let Err(gob_symbols::ResolveError::Ambiguous(c)) = inputs.graph.resolve(old)
        && !exists(inputs, old)
    {
        let names: Vec<String> = c.iter().map(ToString::to_string).collect();
        return Err(usage(
            "E-MOVE-SYMBOL-AMBIGUOUS",
            format!("`{old}` matches several symbols: {}", names.join(", ")),
            "spell the full symref of the one to move",
            RemedyCommand::new("frob", "refactor list").arg(c[0].to_string()),
        ));
    }
    let (old_there, new_there) = (exists(inputs, old), exists(inputs, new));
    if source_done {
        let why = if old_there {
            format!("`{old}` still resolves; the source is not moved yet")
        } else if !new_there {
            format!("`{new}` does not resolve; --source-done needs the moved source in place")
        } else {
            return if whole_impl {
                Ok(())
            } else {
                check_member(inputs, new, &again)
            };
        };
        return Err(usage(
            "E-MOVE-SYMBOL-SOURCE",
            why,
            "move the code in your editor first, or drop --source-done",
            again,
        ));
    }
    if !old_there {
        return Err(usage(
            "E-MOVE-SYMBOL-MISSING",
            format!("`{old}` does not resolve to a symbol"),
            "name an existing symbol as path::name; `frob refactor list PATH` shows the pins of a file",
            RemedyCommand::new("frob", "refactor list").arg(old),
        ));
    }
    if !whole_impl {
        check_member(inputs, old, &again)?;
    }
    if new_there {
        return Err(usage(
            "E-MOVE-SYMBOL-EXISTS",
            format!("`{new}` already exists"),
            "the destination file already defines that name; rename one of them first",
            again,
        ));
    }
    Ok(())
}

// frob:ticket 01MAJWJH9NY23V3F13HVAKG1VN
/// The pins no verb can settle for a symbol that changes file: its owner, its capabilities and reach, and (across crates) the Cargo edge.
fn manual_steps(root: &Path, from_file: &str, to_file: &str, new: &str) -> Vec<Step> {
    let manual = |kind: &str, note: String, command: &str| Step {
        class: "manual".to_owned(),
        kind: kind.to_owned(),
        file: to_file.to_owned(),
        line: None,
        status: "manual".to_owned(),
        note,
        command: Some(command.to_owned()),
    };
    let mut steps = vec![manual(
        "capability",
        format!(
            "`{new}` is read under its new file: capabilities, reach and `owns` are re-evaluated by the checks and may need a new accept or grant; frob never edits them"
        ),
        "frob check",
    )];
    let (a, b) = (crate_dir(root, from_file), crate_dir(root, to_file));
    if a != b {
        steps.push(manual(
            "cargo",
            format!(
                "the symbol leaves crate `{a}` for `{b}`: add the dependency edge its callers need in Cargo.toml and re-read the `owns` globs of both crates"
            ),
            "cargo check",
        ));
    }
    steps
}

// frob:ticket 01MAJWJH9NY23V3F13HVAKG1VN
// frob:ticket 01MAKA8YF4ZV0PB5DGKTT49G9Z
// frob:ticket 01MAKF7SQZ942CJ6HB7281TSBF
// frob:ticket 01MAKF7T90GM2NM0EHC2NCBBZ7
/// Write the text edits, then (with `--source-done`) the approval rekey and the baseline rekeys; a failure after the text puts every earlier write back, the baseline file included.
fn apply(
    ctx: &Context,
    root: &Path,
    carry: (&[Planned], &Approvals, &[Rekey]),
    mut data: PlanData,
    again: &RemedyCommand,
    source_done: bool,
) -> Result<PlanData, CliError> {
    let (edits, ap, lock_rows) = carry;
    write_edits(root, edits).map_err(|e| {
        refusal(
            "E-REFACTOR-PLAN-STALE",
            RefusalClass::GuardNeedsAction,
            format!("{e}; nothing was written"),
            "print the plan again and review it",
            again.clone(),
        )
    })?;
    let baseline = baseline_snapshot(root);
    let fail = |why: String, locks: Vec<gob_fs::Edit>| {
        restore_baseline(&baseline);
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
            again.clone(),
        )
    };
    if source_done {
        let mut locks: Vec<gob_fs::Edit> = Vec::new();
        locks.extend(
            accept::commit(root, ap, &mut data.steps).map_err(|why| fail(why, Vec::new()))?,
        );
        let reason = format!("frob refactor move {} {}", data.from, data.to);
        match symlock::commit(root, lock_rows, false, &reason, &mut data.steps) {
            Ok(edit) => locks.extend(edit),
            Err(why) => return Err(fail(why, locks)),
        }
        for m in data.moves.clone() {
            if let Err(why) = rekey_baseline(ctx, root, &m.from, &m.to, &mut data.steps) {
                return Err(fail(why, locks));
            }
        }
    }
    mark_applied(&mut data.applied, &mut data.steps);
    Ok(data)
}

// frob:ticket 01MAKF7SQZ942CJ6HB7281TSBF
/// The baseline file's path and text now, so a later failure can put it back.
fn baseline_snapshot(root: &Path) -> (PathBuf, Option<String>) {
    let path = root.join(gob_rules::baseline_file_name(root));
    let text = gob_fs::read_optional(&path).ok().flatten();
    (path, text)
}

// frob:ticket 01MAKF7SQZ942CJ6HB7281TSBF
// frob:ticket 01MB8GXFAT4CR1MKKWTZ2ABJC5
/// Put the baseline file back to the snapshot when it changed since.
fn restore_baseline(snap: &(PathBuf, Option<String>)) {
    let now = gob_fs::read_optional(&snap.0).ok().flatten();
    if !changed_since(now.as_deref(), snap.1.as_deref()) {
        return;
    }
    let _ = match &snap.1 {
        Some(text) => std::fs::write(&snap.0, text),
        None => std::fs::remove_file(&snap.0),
    };
}

/// Whether the baseline text `now` differs from the `snapshot` text (`None` is an absent file).
// frob:ticket 01MB8GXFAT4CR1MKKWTZ2ABJC5
fn changed_since(now: Option<&str>, snapshot: Option<&str>) -> bool {
    now != snapshot
}

/// What one symbol of the plan contributes.
struct Part {
    file: String,
    from: String,
    new: String,
    pins: Vec<Pin>,
    ap: Approvals,
    lock_rows: Vec<Rekey>,
    edits: Vec<Planned>,
}

// frob:ticket 01MAKF7SQZ942CJ6HB7281TSBF
/// `steps` without a step equal to an earlier one (two symbols of one plan can leave the same pin).
fn deduped(steps: Vec<Step>) -> Vec<Step> {
    let mut out: Vec<Step> = Vec::new();
    for s in steps {
        if !out.contains(&s) {
            out.push(s);
        }
    }
    out
}

// frob:ticket 01MAKF7SQZ942CJ6HB7281TSBF
/// The refusal for sources that cannot be one plan: the same symbol twice, a symbol with one of its members, or two that would land on one name.
fn clashes(
    pairs: &[(&Target, String)],
    target_help: &dyn Fn(String) -> CliError,
) -> Result<(), CliError> {
    for (i, (a, an)) in pairs.iter().enumerate() {
        for (b, bn) in &pairs[i + 1..] {
            if overlaps(&a.text, &b.text) || overlaps(an, bn) {
                return Err(target_help(format!(
                    "`{}` and `{}` name the same symbol, a symbol and its member, or two symbols that would land on one name",
                    a.text, b.text
                )));
            }
        }
    }
    Ok(())
}

// frob:ticket 01MAJWJH9NY23V3F13HVAKG1VN
// frob:ticket 01MAKA8YF4ZV0PB5DGKTT49G9Z
// frob:ticket 01MAKF7SQZ942CJ6HB7281TSBF
// frob:ticket 01MAKA8Z01HSP32JCKCXQ7T7YH
// frob:ticket 01MAKF7T90GM2NM0EHC2NCBBZ7
/// Plan (and with `apply` write) the move of every symbol of `froms` to `dest`; one plan, one digest, one all-or-nothing write.
#[allow(clippy::too_many_lines)] // one linear plan, judge and write flow
pub(crate) fn run(
    ctx: &Context,
    root: &Path,
    froms: &[Target],
    dest: &Target,
    flags: (bool, Option<&str>, bool),
) -> Result<PlanData, CliError> {
    let (do_apply, want_digest, source_done) = flags;
    let to_file = dest.path.as_str();
    let full = preview_all(froms.iter().map(|f| f.text.as_str()), to_file);
    let target_help = |why: String| {
        usage(
            "E-MOVE-SYMBOL-TARGET",
            why,
            "pass plain `path::name` or `path::Type.method` symbols, or an impl block `path::Type[Trait]`, and a destination file",
            preview_all(["crates/a/src/old.rs::name"], "crates/a/src/new.rs"),
        )
    };
    if dest.is_dir || dest.is_symref || froms.iter().any(|f| f.path == to_file) {
        return Err(target_help(format!(
            "`{to_file}` is not a different destination file (a file path, not a directory, a symbol or a source file)"
        )));
    }
    let inputs = Inputs::collect(root)?;
    let mut sources: Vec<(Target, String)> = Vec::new();
    let mut whole: BTreeSet<String> = BTreeSet::new();
    for from in froms {
        if from.text.contains('[') {
            for (old, new, member) in impl_block_moves(&inputs, from, to_file, source_done)? {
                if member {
                    whole.insert(old.clone());
                }
                let target = Target {
                    text: old,
                    path: from.path.clone(),
                    is_symref: true,
                    is_dir: false,
                };
                sources.push((target, new));
            }
            continue;
        }
        let Some(new) = moved_symref(&from.text, to_file) else {
            return Err(target_help(format!(
                "`{}` is not a plain `path::name` or `path::Type.method` symbol",
                from.text
            )));
        };
        sources.push((from.clone(), new));
    }
    let pairs: Vec<(&Target, String)> = sources.iter().map(|(t, n)| (t, n.clone())).collect();
    clashes(&pairs, &target_help)?;
    for (from, new) in &pairs {
        let whole_impl = whole.contains(&from.text);
        check_symbols(&inputs, (&from.text, new), &full, source_done, whole_impl)?;
    }
    let lock =
        gob_lock::LockFile::load(&crate::refactor_rekey::lock_path(root)).unwrap_or_default();
    let mut source: BTreeMap<String, String> = BTreeMap::new();
    let mut merged: BTreeMap<String, Planned> = BTreeMap::new();
    let mut parts: Vec<Part> = Vec::new();
    for (from, new) in &pairs {
        let (mut pins, _) = gather_with(ctx, root, from, false)?;
        settle_pins(&inputs, &mut pins, &from.text, new, source_done);
        let edits = plan_edits_over(root, &pins, &from.text, new, &source);
        for e in &edits {
            source.insert(e.file.clone(), e.after.clone());
            let slot = merged.entry(e.file.clone()).or_insert_with(|| Planned {
                lines: Vec::new(),
                ..e.clone()
            });
            slot.after.clone_from(&e.after);
            slot.lines.extend(&e.lines);
            slot.lines.sort_unstable();
            slot.lines.dedup();
        }
        let ap = accept::collect(&inputs, &lock, (&from.text, new), false);
        let same_crate = crate_dir(root, &from.path) == crate_dir(root, to_file);
        let lock_rows = symlock::plan_rows(&lock, &from.text, new, same_crate);
        parts.push(Part {
            file: from.path.clone(),
            from: from.text.clone(),
            new: new.clone(),
            pins,
            ap,
            lock_rows,
            edits,
        });
    }
    let edits: Vec<Planned> = merged.into_values().collect();
    let all_pins: Vec<Pin> = parts.iter().flat_map(|p| p.pins.iter().cloned()).collect();
    let (from_text, to_text) = (
        parts
            .iter()
            .map(|p| p.from.as_str())
            .collect::<Vec<_>>()
            .join(", "),
        parts
            .iter()
            .map(|p| p.new.as_str())
            .collect::<Vec<_>>()
            .join(", "),
    );
    let plan_digest = crate::refactor_rename::digest(&from_text, &to_text, &edits, &all_pins);
    if want_digest.is_some_and(|d| d != plan_digest) {
        return Err(refusal(
            "E-REFACTOR-PLAN-STALE",
            RefusalClass::GuardNeedsAction,
            "the files the plan was built from changed since it was printed".to_owned(),
            "print the plan again and review it",
            full,
        ));
    }
    let mut again = full.clone();
    if source_done {
        again = again.switch("source-done");
    }
    let apply_cmd = full.clone().switch("apply").switch("source-done").render();
    let mut rows = Vec::new();
    let mut approvals = Approvals::default();
    let mut lock_rows: Vec<Rekey> = Vec::new();
    let (mut planned, mut accepted, mut manual) = (Vec::new(), Vec::new(), Vec::new());
    for p in &mut parts {
        p.pins
            .retain(|x| !(x.kind == "approval" && p.ap.old_subjects().any(|o| o == x.key)));
        p.pins
            .retain(|x| !(x.kind == "lock" && p.lock_rows.iter().any(|r| r.old == x.key)));
        planned.extend(plan_steps(
            &p.edits,
            &p.pins,
            (&p.from, &p.new),
            source_done,
            &again,
            "the moved symbol's key names its new file and has no row there, so it is a fresh attestation",
        ));
        accepted.extend(accept::steps(&p.ap, source_done, &apply_cmd));
        manual.extend(manual_steps(root, &p.file, to_file, &p.new));
        accepted.extend(symlock::steps(&p.lock_rows, source_done, &apply_cmd));
        lock_rows.extend(p.lock_rows.iter().cloned());
        rows.extend(p.ap.plan.rows.iter().cloned());
        approvals.pre.extend(p.ap.pre.clone());
    }
    rows.sort_by(|a, b| a.old.cmp(&b.old));
    rows.dedup();
    approvals.plan = LockPlan {
        rows,
        refs: Vec::new(),
    };
    let mut steps = deduped(planned);
    steps.extend(deduped(accepted));
    steps.extend(accept::stale_file_steps(&lock, &edits));
    steps.extend(deduped(manual));
    let data = PlanData {
        schema: SCHEMA_ID.to_owned(),
        from: from_text,
        to: to_text,
        moves: parts
            .iter()
            .map(|p| SymbolMove {
                from: p.from.clone(),
                to: p.new.clone(),
            })
            .collect(),
        kind: "symbol".to_owned(),
        applied: false,
        plan_digest,
        steps,
        files: edits.iter().map(|e| e.file.clone()).collect(),
    };
    if !do_apply {
        return Ok(data);
    }
    let lock_name = gob_lock::file_name(frob_ack::PRODUCT);
    let mut paths: Vec<&str> = froms.iter().map(|f| f.path.as_str()).collect();
    paths.push(to_file);
    paths.extend(edits.iter().map(|e| e.file.as_str()));
    if source_done && !(approvals.is_empty() && lock_rows.is_empty()) {
        paths.push(&lock_name);
    }
    paths.sort_unstable();
    paths.dedup();
    crate::refactor_lease::require_lease(
        ctx,
        root,
        &paths
            .iter()
            .map(|path| crate::refactor_lease::Written {
                path,
                is_dir: false,
            })
            .collect::<Vec<_>>(),
    )?;
    apply(
        ctx,
        root,
        (&edits, &approvals, &lock_rows),
        data,
        &again,
        source_done,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/frob/src/refactor_move_symbol.rs::moved_symref
    #[test]
    fn a_plain_symbol_or_inherent_member_keeps_its_name_and_takes_the_new_file() {
        assert_eq!(
            moved_symref("src/a.rs::f", "src/b.rs").as_deref(),
            Some("src/b.rs::f")
        );
        assert_eq!(
            moved_symref("src/a.rs::T.new", "src/b.rs").as_deref(),
            Some("src/b.rs::T.new")
        );
        assert_eq!(moved_symref("src/a.rs::T.new.x", "src/b.rs"), None);
        assert_eq!(moved_symref("src/a.rs::T.", "src/b.rs"), None);
        assert_eq!(moved_symref("src/a.rs::impl[X for T].f", "src/b.rs"), None);
        assert_eq!(moved_symref("src/a.rs", "src/b.rs"), None);
    }

    // frob:tests crates/frob/src/refactor_move_symbol.rs::overlaps
    #[test]
    fn a_symbol_overlaps_itself_and_its_members_only() {
        assert!(overlaps("a.rs::T", "a.rs::T"));
        assert!(overlaps("a.rs::T", "a.rs::T.f"));
        assert!(overlaps("a.rs::T.f", "a.rs::T"));
        assert!(!overlaps("a.rs::T", "a.rs::Tx"));
        assert!(!overlaps("a.rs::T.f", "a.rs::T.g"));
    }
}

#[cfg(test)]
mod split_helper_tests {
    use super::*;

    // frob:ticket 01MB8GXFAT4CR1MKKWTZ2ABJC5
    // frob:tests crates/frob/src/refactor_move_symbol.rs::changed_since
    #[test]
    fn an_absent_file_that_appeared_counts_as_changed() {
        assert!(changed_since(Some("x"), None));
    }

    // frob:ticket 01MB8GXFAT4CR1MKKWTZ2ABJC5
    // frob:tests crates/frob/src/refactor_move_symbol.rs::changed_since
    #[test]
    fn identical_text_is_not_changed() {
        assert!(!changed_since(Some("x"), Some("x")));
    }
}
