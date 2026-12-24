//! `frob refactor move SYMREF TO_FILE [--apply] [--source-done]`: the symbol form of `move`
//! (docs/design/shared/refactoring.md, slice R5). The symbol keeps its name and changes its file, so its symref changes.
//! Like `rename`, frob moves what frob pinned and the editor moves the code: `frob:tests` and accept-at text is
//! rewritten all-or-nothing, lock rows are `reapprove` steps (never rewritten), owner, capability and Cargo changes are
//! `manual`, and with `--source-done` baseline keys follow the symbol.

// frob:ticket 01MAJWJH9NY23V3F13HVAKG1VN

use std::path::Path;

use frob_ack::Inputs;
use gob_cli::{CliError, Context, RefusalClass};
use gob_diagnostics::RemedyCommand;

use crate::refactor_accept_rekey::{self as accept, Approvals};
use crate::refactor_cmd::gather_with;
use crate::refactor_move::{PlanData, SCHEMA_ID, Step, refusal, reverted, write_edits};
use crate::refactor_rename::{exists, plan_edits, plan_steps, rekey_baseline, settle_pins};
use crate::refactor_target::Target;

/// The command that previews a symbol move.
fn preview(symref: &str, to_file: &str) -> RemedyCommand {
    RemedyCommand::new("frob", "refactor move")
        .arg(symref)
        .arg(to_file)
}

/// A usage refusal that names the preview command.
fn usage(code: &str, message: String, remedy: &str, next: RemedyCommand) -> CliError {
    refusal(code, RefusalClass::UsageError, message, remedy, next)
}

// frob:ticket 01MAJWJH9NY23V3F13HVAKG1VN
/// The symref after the move (`to_file::qual`), or `None` for a symref that is not a plain top-level `path::name`.
pub(crate) fn moved_symref(symref: &str, to_file: &str) -> Option<String> {
    let (_, qual) = symref.split_once("::")?;
    if qual.is_empty() || qual.contains(['[', ']', ':', '.']) {
        return None;
    }
    Some(format!("{to_file}::{qual}"))
}

// frob:ticket 01MAJWJH9NY23V3F13HVAKG1VN
/// The directory of the nearest `Cargo.toml` at or above `file`'s directory, relative to `root`; empty when there is none.
fn crate_dir(root: &Path, file: &str) -> String {
    let mut dir = Path::new(file).parent();
    while let Some(d) = dir {
        if root.join(d).join("Cargo.toml").is_file() {
            return d.to_string_lossy().replace('\\', "/");
        }
        dir = d.parent().filter(|p| !d.as_os_str().is_empty() && p != &d);
    }
    String::new()
}

// frob:ticket 01MAJWJH9NY23V3F13HVAKG1VN
/// The refusals before anything is planned: the symbol, its new key and the destination must be in the state the flags say.
fn check_symbols(
    inputs: &Inputs,
    old: &str,
    new: &str,
    dest: &str,
    source_done: bool,
) -> Result<(), CliError> {
    let again = preview(old, dest);
    if let Err(gob_symbols::ResolveError::Ambiguous(c)) = inputs.graph.resolve(old) {
        if !exists(inputs, old) {
            let names: Vec<String> = c.iter().map(ToString::to_string).collect();
            return Err(usage(
                "E-MOVE-SYMBOL-AMBIGUOUS",
                format!("`{old}` matches several symbols: {}", names.join(", ")),
                "spell the full symref of the one to move",
                RemedyCommand::new("frob", "refactor list").arg(c[0].to_string()),
            ));
        }
    }
    let (old_there, new_there) = (exists(inputs, old), exists(inputs, new));
    if source_done {
        let why = if old_there {
            format!("`{old}` still resolves; the source is not moved yet")
        } else if !new_there {
            format!("`{new}` does not resolve; --source-done needs the moved source in place")
        } else {
            return Ok(());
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
/// Write the text edits, then (with `--source-done`) the approval rekey and the baseline rekey; a failure after the text puts every earlier write back.
fn apply(
    ctx: &Context,
    root: &Path,
    edits: &[crate::refactor_move::Planned],
    ap: &Approvals,
    mut data: PlanData,
    source_done: bool,
) -> Result<PlanData, CliError> {
    let again = preview(&data.from, dest_of(&data.to));
    write_edits(root, edits).map_err(|e| {
        refusal(
            "E-REFACTOR-PLAN-STALE",
            RefusalClass::GuardNeedsAction,
            format!("{e}; nothing was written"),
            "print the plan again and review it",
            again.clone(),
        )
    })?;
    let fail = |why: String, lock: Option<gob_fs::Edit>| {
        let lock_back = lock.map(|e| gob_fs::commit_atomic(&[accept::undone(&e)]).is_ok());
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
        let lock = accept::commit(root, ap, &mut data.steps).map_err(|why| fail(why, None))?;
        if let Err(why) = rekey_baseline(ctx, root, &data.from, &data.to, &mut data.steps) {
            return Err(fail(why, lock));
        }
    }
    data.applied = true;
    for s in data.steps.iter_mut().filter(|s| s.status == "planned") {
        "done".clone_into(&mut s.status);
    }
    Ok(data)
}

/// The destination file of a new symref `file::name`.
fn dest_of(new_symref: &str) -> &str {
    new_symref.split_once("::").map_or(new_symref, |(f, _)| f)
}

// frob:ticket 01MAJWJH9NY23V3F13HVAKG1VN
// frob:ticket 01MAKA8YF4ZV0PB5DGKTT49G9Z
/// Plan (and with `apply` write) the move of `from` to `to_file`.
pub(crate) fn run(
    ctx: &Context,
    root: &Path,
    from: &Target,
    dest: &Target,
    flags: (bool, Option<&str>, bool),
) -> Result<PlanData, CliError> {
    let (do_apply, want_digest, source_done) = flags;
    let to_file = dest.path.as_str();
    let target_help = |why: String| {
        usage(
            "E-MOVE-SYMBOL-TARGET",
            why,
            "pass a plain top-level `path::name` and a destination file; methods, generic and impl-qualified symbols are not supported yet (move the type, or rename in place with `frob refactor rename`)",
            preview("crates/a/src/old.rs::name", "crates/a/src/new.rs"),
        )
    };
    let Some(new) = moved_symref(&from.text, to_file) else {
        return Err(target_help(format!(
            "`{}` is not a plain top-level `path::name` symbol",
            from.text
        )));
    };
    if dest.is_dir || dest.is_symref || to_file == from.path {
        return Err(target_help(format!(
            "`{to_file}` is not a different destination file (a file path, not a directory, a symbol or the source file)"
        )));
    }
    let inputs = Inputs::collect(root)?;
    check_symbols(&inputs, &from.text, &new, to_file, source_done)?;
    let (mut pins, _) = gather_with(ctx, root, from, false)?;
    settle_pins(&inputs, &mut pins, &from.text, &new, source_done);
    let edits = plan_edits(root, &pins, &from.text, &new);
    let lock = gob_lock::LockFile::load(&crate::refactor_rekey::lock_path(root)).unwrap_or_default();
    let ap = accept::collect(&inputs, &lock, (&from.text, &new), false);
    let plan_digest = crate::refactor_rename::digest(&from.text, &new, &edits, &pins);
    if want_digest.is_some_and(|d| d != plan_digest) {
        return Err(refusal(
            "E-REFACTOR-PLAN-STALE",
            RefusalClass::GuardNeedsAction,
            "the files the plan was built from changed since it was printed".to_owned(),
            "print the plan again and review it",
            preview(&from.text, to_file),
        ));
    }
    let mut again = preview(&from.text, to_file);
    if source_done {
        again = again.switch("source-done");
    }
    pins.retain(|p| !(p.kind == "approval" && ap.old_subjects().any(|o| o == p.key)));
    let mut steps = plan_steps(
        &edits,
        &pins,
        (&from.text, &new),
        source_done,
        &again,
        "the moved symbol's key names its new file and has no row there, so it is a fresh attestation",
    );
    steps.extend(accept::steps(
        &ap,
        source_done,
        &preview(&from.text, to_file)
            .switch("apply")
            .switch("source-done")
            .render(),
    ));
    steps.extend(accept::stale_file_steps(&lock, &edits));
    steps.extend(manual_steps(root, &from.path, to_file, &new));
    let data = PlanData {
        schema: SCHEMA_ID.to_owned(),
        from: from.text.clone(),
        to: new,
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
    let mut paths = vec![from.path.as_str(), to_file];
    if source_done && !ap.is_empty() {
        paths.push(&lock_name);
    }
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
    apply(ctx, root, &edits, &ap, data, source_done)
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/frob/src/refactor_move_symbol.rs::moved_symref
    #[test]
    fn a_plain_symbol_keeps_its_name_and_takes_the_new_file() {
        assert_eq!(
            moved_symref("src/a.rs::f", "src/b.rs").as_deref(),
            Some("src/b.rs::f")
        );
        assert_eq!(moved_symref("src/a.rs::T.new", "src/b.rs"), None);
        assert_eq!(moved_symref("src/a.rs::impl[X for T].f", "src/b.rs"), None);
        assert_eq!(moved_symref("src/a.rs", "src/b.rs"), None);
    }
}
