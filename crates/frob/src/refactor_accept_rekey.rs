//! `frob refactor rename` and the symbol form of `move`: carry the `accept:SYMREF:RULE` approval rows of a renamed or moved
//! symbol to its new symref (docs/design/shared/refactoring.md, sections 6 and 7).
//!
//! Only the subject changes; approver, fingerprint, claim and time stay. The rekey is carried only when the symbol's facet
//! digests recomputed at the new symref equal the ones the old symref had (a rename leaves out `sig`, which holds the symbol's
//! own name, and compares the other four); otherwise the row is refused and the plan says `reapprove`. A signed row is never
//! rewritten (its signature covers the subject), a lock `[[symbol]]` row is never touched, and an approval of a file whose text
//! the plan edits is listed as `reapprove` because its file fingerprint changes.

// frob:ticket 01MAKA8YF4ZV0PB5DGKTT49G9Z

use std::collections::BTreeMap;
use std::path::Path;

use frob_ack::Inputs;
use gob_lock::LockFile;
use gob_symbols::{Digests, Symref};

use crate::approve_cmd::split_accept;
use crate::refactor_carry::rekeyed_approvals;
use crate::refactor_move::{Planned, Step};
use crate::refactor_pins::{REAPPROVE, REKEY};
use crate::refactor_rekey::{LockPlan, Rekey, lock_path};
use crate::refactor_rename::replace_symref;

/// The approval rekeys of one rename or symbol move, with the digests their old symrefs had.
#[derive(Debug, Clone, Default)]
pub(crate) struct Approvals {
    /// The rows (`accept:OLD:RULE` to `accept:NEW:RULE`) the plan would carry.
    pub plan: LockPlan,
    /// Digest text per old symref that could be read (the tree, else the lock row).
    pub pre: BTreeMap<String, String>,
    /// The renamed symbol itself, whose `sig` is left out of the comparison; `None` for a move.
    pub renamed: Option<String>,
}

impl Approvals {
    /// True when no approval row names the symbol.
    pub fn is_empty(&self) -> bool {
        self.plan.rows.is_empty()
    }

    /// The old subjects, for the plan digest and for dropping the generic approval pins.
    pub fn old_subjects(&self) -> impl Iterator<Item = &str> {
        self.plan.rows.iter().map(|r| r.old.as_str())
    }
}

/// One comparable text for a symbol's facet digests; `sig` is left out when `skip_sig`.
fn facet_text(d: &Digests, skip_sig: bool) -> String {
    let sig = if skip_sig {
        String::new()
    } else {
        d.sig.to_string()
    };
    format!("{sig} {} {} {} {}", d.body, d.doc, d.attr, d.contract)
}

// frob:ticket 01MAKA8YF4ZV0PB5DGKTT49G9Z
/// The unsigned `accept:SYMREF:RULE` rows whose symref is `old` or one of its members, with `new` in place of `old`.
pub(crate) fn plan_rows(lock: &LockFile, old: &str, new: &str) -> LockPlan {
    let mut rows: Vec<Rekey> = lock
        .approvals
        .iter()
        .filter(|a| a.sig.is_none())
        .filter_map(|a| {
            let (path, rule) = split_accept(&a.subject)?;
            let named = path == old || path.strip_prefix(old).is_some_and(|r| r.starts_with('.'));
            let moved = replace_symref(path, old, new).0;
            (named && moved != path).then(|| Rekey {
                old: a.subject.clone(),
                new: format!("accept:{moved}:{rule}"),
            })
        })
        .collect();
    rows.sort_by(|a, b| a.old.cmp(&b.old));
    rows.dedup();
    LockPlan {
        rows,
        refs: Vec::new(),
    }
}

// frob:ticket 01MAKA8YF4ZV0PB5DGKTT49G9Z
/// The rekeys of a rename (`renamed`) or a symbol move of `old` to `new`, and what each old symref's digests are now.
///
/// `inputs` is the tree before the edits; a symref that no longer resolves there (`--source-done`) is read from its lock row.
pub(crate) fn collect(
    inputs: &Inputs,
    lock: &LockFile,
    names: (&str, &str),
    renamed: bool,
) -> Approvals {
    let (old, new) = names;
    let plan = plan_rows(lock, old, new);
    let renamed = renamed.then(|| old.to_owned());
    let mut pre = BTreeMap::new();
    for r in &plan.rows {
        let Some((path, _)) = split_accept(&r.old) else {
            continue;
        };
        let skip = renamed.as_deref() == Some(path);
        let text = Symref::parse(path)
            .ok()
            .and_then(|s| {
                inputs
                    .graph
                    .get(&s)
                    .map(|rec| facet_text(&rec.digests, skip))
            })
            .or_else(|| lock.entries.get(path).map(|e| lock_text(e, skip)));
        if let Some(t) = text {
            pre.insert(path.to_owned(), t);
        }
    }
    Approvals { plan, pre, renamed }
}

/// [`facet_text`] of a lock row.
fn lock_text(e: &gob_lock::LockEntry, skip_sig: bool) -> String {
    let sig = if skip_sig { "" } else { e.sig.as_str() };
    format!("{sig} {} {} {} {}", e.body, e.doc, e.attr, e.contract)
}

// frob:ticket 01MAKA8YF4ZV0PB5DGKTT49G9Z
/// Split the plan by the tree after the edits: rows whose new symref has the old digests, and rows that would change one.
pub(crate) fn verify(post: &Inputs, ap: &Approvals) -> (Vec<Rekey>, Vec<Rekey>) {
    let (mut carried, mut refused) = (Vec::new(), Vec::new());
    for r in &ap.plan.rows {
        let skip = |path: &str| ap.renamed.as_deref() == Some(path);
        let old_path = split_accept(&r.old).map(|(p, _)| p);
        let new_path = split_accept(&r.new).map(|(p, _)| p);
        let same = old_path.zip(new_path).is_some_and(|(o, n)| {
            let now = Symref::parse(n).ok().and_then(|s| {
                post.graph
                    .get(&s)
                    .map(|rec| facet_text(&rec.digests, skip(o)))
            });
            ap.pre.get(o).is_some_and(|was| now.as_ref() == Some(was))
        });
        if same {
            carried.push(r.clone());
        } else {
            refused.push(r.clone());
        }
    }
    (carried, refused)
}

// frob:ticket 01MAKA8YF4ZV0PB5DGKTT49G9Z
/// The `frob.lock` edit that renames the subjects of `rows`, nothing else; `None` when no row is carried.
pub(crate) fn lock_edit(root: &Path, rows: &[Rekey]) -> Result<Option<gob_fs::Edit>, String> {
    if rows.is_empty() {
        return Ok(None);
    }
    let path = lock_path(root);
    let lock = LockFile::load(&path).map_err(|e| e.to_string())?;
    let plan = LockPlan {
        rows: rows.to_vec(),
        refs: Vec::new(),
    };
    let after = rekeyed_approvals(&lock, &plan)
        .to_toml()
        .map_err(|e| e.to_string())?;
    let before = gob_fs::read_optional(&path).map_err(|e| e.to_string())?;
    Ok(Some(gob_fs::Edit {
        path,
        before,
        after,
    }))
}

// frob:ticket 01MAKA8YF4ZV0PB5DGKTT49G9Z
/// Read the tree the text edits left, carry the rows whose digests still match, write the `frob.lock` edit and turn the other rows' steps into `reapprove` steps; returns the edit written, for [`undone`].
pub(crate) fn commit(
    root: &Path,
    ap: &Approvals,
    steps: &mut [Step],
) -> Result<Option<gob_fs::Edit>, String> {
    if ap.is_empty() {
        return Ok(None);
    }
    let post = Inputs::collect(root).map_err(|e| e.to_string())?;
    let (carried, refused) = verify(&post, ap);
    mark_refused(steps, &refused);
    let edit = lock_edit(root, &carried)?;
    if let Some(e) = &edit {
        gob_fs::commit_atomic(std::slice::from_ref(e)).map_err(|e| e.to_string())?;
    }
    Ok(edit)
}

/// The same edit run backwards, to put the lock back after a later failure.
pub(crate) fn undone(edit: &gob_fs::Edit) -> gob_fs::Edit {
    gob_fs::Edit {
        path: edit.path.clone(),
        before: Some(edit.after.clone()),
        after: edit.before.clone().unwrap_or_default(),
    }
}

// frob:ticket 01MAKA8YF4ZV0PB5DGKTT49G9Z
/// The plan's approval steps: one rekey per row (planned once the source is in place, deferred until `--source` or `--source-done`).
pub(crate) fn steps(ap: &Approvals, verifiable: bool, again: &str) -> Vec<Step> {
    ap.plan
        .rows
        .iter()
        .map(|r| Step {
            class: REKEY.to_owned(),
            kind: "approval".to_owned(),
            file: "frob.lock".to_owned(),
            line: None,
            status: if verifiable { "planned" } else { "deferred" }.to_owned(),
            note: format!(
                "{} -> {}: only the subject changes; carried when the symbol's digests at the new name equal the old ones{}, else it becomes a reapprove step",
                r.old,
                r.new,
                if ap.renamed.is_some() {
                    " (the name inside `sig` is left out)"
                } else {
                    ""
                }
            ),
            command: (!verifiable).then(|| again.to_owned()),
        })
        .collect()
}

// frob:ticket 01MAKA8YF4ZV0PB5DGKTT49G9Z
/// Turn the steps of `refused` rows into `reapprove` steps naming `frob approve NEW`; a row that was carried is `done` by the caller.
pub(crate) fn mark_refused(steps: &mut [Step], refused: &[Rekey]) {
    for r in refused {
        let prefix = format!("{} -> {}", r.old, r.new);
        for s in steps
            .iter_mut()
            .filter(|s| s.kind == "approval" && s.note.starts_with(&prefix))
        {
            REAPPROVE.clone_into(&mut s.class);
            "deferred".clone_into(&mut s.status);
            s.note = format!(
                "{prefix}: a digest differs at the new name, so the approval is not carried; the old row is left"
            );
            s.command = Some(format!("frob approve {}", r.new));
        }
    }
}

// frob:ticket 01MAKA8YF4ZV0PB5DGKTT49G9Z
/// Approvals of a whole file whose text the plan edits: the file fingerprint they recorded no longer matches, so each is a `reapprove` step.
pub(crate) fn stale_file_steps(lock: &LockFile, edits: &[Planned]) -> Vec<Step> {
    let mut out = Vec::new();
    for a in &lock.approvals {
        let Some((path, _)) = split_accept(&a.subject) else {
            continue;
        };
        if path.contains("::") || !edits.iter().any(|e| e.file == path) {
            continue;
        }
        out.push(Step {
            class: REAPPROVE.to_owned(),
            kind: "approval".to_owned(),
            file: "frob.lock".to_owned(),
            line: None,
            status: "deferred".to_owned(),
            note: format!(
                "{}: the plan edits `{path}`, so the file fingerprint this approval recorded changes; never carried",
                a.subject
            ),
            command: Some(format!("frob approve {}", a.subject)),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use gob_lock::ApprovalEntry;

    fn row(subject: &str, sig: Option<&str>) -> ApprovalEntry {
        let mut text = format!(
            "subject = \"{subject}\"\nclass = \"accept\"\nfingerprint = \"f\"\nclaim = \"c\"\ndecision = \"approved\"\ntier = \"review\"\napproved_by = \"human:a@b\"\nassurance = \"claimed\"\nat = \"t\"\n"
        );
        if let Some(s) = sig {
            text.push_str("sig = \"");
            text.push_str(s);
            text.push_str("\"\n");
        }
        toml::from_str(&text).expect("approval row")
    }

    fn lock(rows: &[(&str, Option<&str>)]) -> LockFile {
        LockFile {
            approvals: rows.iter().map(|(s, g)| row(s, *g)).collect(),
            ..LockFile::default()
        }
    }

    // frob:tests crates/frob/src/refactor_accept_rekey.rs::plan_rows
    #[test]
    fn unsigned_rows_of_the_symbol_and_its_members_are_planned_and_nothing_else() {
        let l = lock(&[
            ("accept:src/a.rs::T:CAP001", None),
            ("accept:src/a.rs::T.new:CAP001", None),
            ("accept:src/a.rs::Tx:CAP001", None),
            ("accept:src/a.rs::T:DOC001", Some("sig")),
            ("accept:src/a.rs:DOC001", None),
            ("link:x:y", None),
        ]);
        let plan = plan_rows(&l, "src/a.rs::T", "src/b.rs::U");
        let pairs: Vec<(&str, &str)> = plan
            .rows
            .iter()
            .map(|r| (r.old.as_str(), r.new.as_str()))
            .collect();
        assert_eq!(
            pairs,
            [
                (
                    "accept:src/a.rs::T.new:CAP001",
                    "accept:src/b.rs::U.new:CAP001"
                ),
                ("accept:src/a.rs::T:CAP001", "accept:src/b.rs::U:CAP001"),
            ]
        );
    }

    // frob:tests crates/frob/src/refactor_accept_rekey.rs::lock_edit
    #[test]
    fn only_the_subject_changes_and_a_signed_row_is_left() {
        let dir = tempfile::tempdir().expect("tmp");
        let l = lock(&[("accept:a.rs::f:R", None), ("accept:a.rs::f:S", Some("x"))]);
        std::fs::write(lock_path(dir.path()), l.to_toml().expect("toml")).expect("write");
        let plan = plan_rows(&l, "a.rs::f", "a.rs::g");
        let edit = lock_edit(dir.path(), &plan.rows)
            .expect("edit")
            .expect("some");
        let out: LockFile = LockFile::from_toml(&edit.after).expect("parse");
        let subjects: Vec<&str> = out.approvals.iter().map(|a| a.subject.as_str()).collect();
        assert_eq!(subjects, ["accept:a.rs::f:S", "accept:a.rs::g:R"]);
        assert_eq!(undone(&edit).after, edit.before.clone().unwrap_or_default());
    }

    // frob:tests crates/frob/src/refactor_accept_rekey.rs::mark_refused
    #[test]
    fn a_refused_row_becomes_a_reapprove_step_with_the_approve_command() {
        let l = lock(&[("accept:a.rs::f:R", None)]);
        let ap = Approvals {
            plan: plan_rows(&l, "a.rs::f", "a.rs::g"),
            ..Approvals::default()
        };
        let mut s = steps(&ap, true, "again");
        assert_eq!(
            (s[0].class.as_str(), s[0].status.as_str()),
            ("rekey", "planned")
        );
        mark_refused(&mut s, &ap.plan.rows);
        assert_eq!(s[0].class, "reapprove");
        assert_eq!(
            s[0].command.as_deref(),
            Some("frob approve accept:a.rs::g:R")
        );
    }
}
