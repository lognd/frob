//! The symbol form of `frob refactor move`: carry the `[[symbol]]` lock rows of a moved symbol to its new symref
//! (docs/design/shared/refactoring.md, section 7).
//!
//! A pure move keeps the five facet digests, so the row is only re-keyed (`LockFile::rename`, plus an ack-log `Rename`
//! entry); digests, `acked_by` and `acked_at` are never rewritten. A row is carried only when the tree the text edits left
//! holds the new symref with every recorded digest equal, the move stays inside one crate, and the row is a self-ack (a
//! reviewer verdict covers a packet that names the old path, so it is never carried). Every other row stays where it is and
//! its step is `reapprove` with `frob ack NEW`.
//!
//! `frob refactor rename` uses the same rules with `renamed`: the symbol's own name is inside `sig`, so that one facet is
//! not compared and the carried row takes the `sig` recomputed from the renamed tree; the other four digests must still
//! equal the recorded ones (a `doc` or `body` that spells the old name differs, so that row stays a `reapprove` step).

// frob:ticket 01MAKF7T90GM2NM0EHC2NCBBZ7

use std::path::Path;

use frob_ack::Inputs;
use gob_lock::{LockEntry, LockFile};
use gob_symbols::Symref;

use crate::refactor_move::Step;
use crate::refactor_pins::{REAPPROVE, REKEY};
use crate::refactor_rekey::{Moved, Rekey, lock_path, rekeyed_lock};
use crate::refactor_rename::replace_symref;

// frob:ticket 01MAKF7T90GM2NM0EHC2NCBBZ7
/// The lock keys of `old` or its members with the key they would have under `new`; nothing when the move leaves its crate or a row is not a plain self-ack.
pub(crate) fn plan_rows(lock: &LockFile, old: &str, new: &str, same_crate: bool) -> Vec<Rekey> {
    if !same_crate {
        return Vec::new();
    }
    let mut rows: Vec<Rekey> = lock
        .entries
        .iter()
        .filter(|(k, e)| {
            (k.as_str() == old || k.strip_prefix(old).is_some_and(|r| r.starts_with('.')))
                && carriable(e)
        })
        .map(|(k, _)| Rekey {
            old: k.clone(),
            new: replace_symref(k, old, new).0,
        })
        .collect();
    rows.sort_by(|a, b| a.old.cmp(&b.old));
    rows
}

/// True for a self-ack: no reviewer, verdict or second review is attached to the row.
fn carriable(e: &LockEntry) -> bool {
    e.reviewer.is_none() && e.reviewed.is_none() && e.verdict.is_none() && e.second_review.is_none()
}

// frob:ticket 01MAKF7T90GM2NM0EHC2NCBBZ7
// frob:ticket 01MAMF8M29C4YJZQ61KTMJKXNE
/// Split `rows` by the tree after the edits: rows whose new symref holds every digest the old row recorded (all but `sig` when `renamed`), and the rest.
pub(crate) fn verify(
    post: &Inputs,
    lock: &LockFile,
    rows: &[Rekey],
    renamed: bool,
) -> (Vec<Rekey>, Vec<Rekey>) {
    let (mut carried, mut refused) = (Vec::new(), Vec::new());
    for r in rows {
        let same = lock
            .entries
            .get(&r.old)
            .zip(Symref::parse(&r.new).ok())
            .is_some_and(|(e, s)| {
                post.graph.get(&s).is_some_and(|rec| {
                    let d = &rec.digests;
                    let facets = [
                        (&e.sig, d.sig),
                        (&e.body, d.body),
                        (&e.doc, d.doc),
                        (&e.attr, d.attr),
                        (&e.contract, d.contract),
                    ];
                    facets
                        .iter()
                        .skip(usize::from(renamed))
                        .all(|(was, now)| was.is_empty() || **was == now.to_string())
                })
            });
        if same {
            carried.push(r.clone());
        } else {
            refused.push(r.clone());
        }
    }
    (carried, refused)
}

// frob:ticket 01MAKF7T90GM2NM0EHC2NCBBZ7
// frob:ticket 01MAMF8M29C4YJZQ61KTMJKXNE
/// The `frob.lock` edit that re-keys `rows` and logs each move, then sets each `(key, sig)` of `sigs` on its new row; `None` when no row is carried.
pub(crate) fn lock_edit(
    root: &Path,
    rows: &[Rekey],
    sigs: &[(String, String)],
    reason: &str,
) -> Result<Option<gob_fs::Edit>, String> {
    if rows.is_empty() {
        return Ok(None);
    }
    let path = lock_path(root);
    let lock = LockFile::load(&path).map_err(|e| e.to_string())?;
    let at = gob_time::Clock::now(&gob_time::SystemClock).precise();
    let actor = gob_git::Repo::discover(root)
        .ok()
        .and_then(|r| r.config_user())
        .map_or_else(|| "unknown".to_owned(), |(n, e)| format!("{n} <{e}>"));
    let plan = crate::refactor_rekey::LockPlan {
        rows: rows.to_vec(),
        refs: Vec::new(),
    };
    let who = Moved {
        actor: &actor,
        at: &at,
        reason,
    };
    let mut moved = rekeyed_lock(&lock, &plan, &who)?;
    for (key, sig) in sigs {
        if let Some(e) = moved.entries.get_mut(key) {
            sig.clone_into(&mut e.sig);
        }
    }
    let after = moved.to_toml().map_err(|e| e.to_string())?;
    let before = gob_fs::read_optional(&path).map_err(|e| e.to_string())?;
    Ok(Some(gob_fs::Edit {
        path,
        before,
        after,
    }))
}

// frob:ticket 01MAKF7T90GM2NM0EHC2NCBBZ7
// frob:ticket 01MAMF8M29C4YJZQ61KTMJKXNE
/// Read the tree the text edits left, re-key the rows whose digests still match and turn the others' steps into `reapprove`; returns the edit written, for the caller's undo.
/// With `renamed` the carried rows also take the new symbol's recomputed `sig`.
pub(crate) fn commit(
    root: &Path,
    rows: &[Rekey],
    renamed: bool,
    reason: &str,
    steps: &mut [Step],
) -> Result<Option<gob_fs::Edit>, String> {
    if rows.is_empty() {
        return Ok(None);
    }
    let post = Inputs::collect(root).map_err(|e| e.to_string())?;
    let lock = LockFile::load(&lock_path(root)).map_err(|e| e.to_string())?;
    let (carried, refused) = verify(&post, &lock, rows, renamed);
    mark_refused(steps, &refused);
    let sigs: Vec<(String, String)> = carried
        .iter()
        .filter(|_| renamed)
        .filter_map(|r| {
            let rec = post.graph.get(&Symref::parse(&r.new).ok()?)?;
            Some((r.new.clone(), rec.digests.sig.to_string()))
        })
        .collect();
    let edit = lock_edit(root, &carried, &sigs, reason)?;
    if let Some(e) = &edit {
        gob_fs::commit_atomic(std::slice::from_ref(e)).map_err(|e| e.to_string())?;
    }
    Ok(edit)
}

// frob:ticket 01MAKF7T90GM2NM0EHC2NCBBZ7
/// The plan's lock steps: one rekey per row (planned with the source in place, else deferred to `again`).
pub(crate) fn steps(rows: &[Rekey], verifiable: bool, again: &str) -> Vec<Step> {
    rows.iter()
        .map(|r| Step {
            class: REKEY.to_owned(),
            kind: "lock".to_owned(),
            file: "frob.lock".to_owned(),
            line: None,
            status: if verifiable { "planned" } else { "deferred" }.to_owned(),
            note: format!(
                "{} -> {}: the key changes (a rename also recomputes `sig`); carried when every digest at the new name equals the recorded one, else it becomes a reapprove step",
                r.old, r.new
            ),
            command: (!verifiable).then(|| again.to_owned()),
        })
        .collect()
}

// frob:ticket 01MAKF7T90GM2NM0EHC2NCBBZ7
/// Turn the steps of `refused` rows into `reapprove` steps naming `frob ack NEW`.
pub(crate) fn mark_refused(steps: &mut [Step], refused: &[Rekey]) {
    for r in refused {
        let prefix = format!("{} -> {}", r.old, r.new);
        for s in steps
            .iter_mut()
            .filter(|s| s.kind == "lock" && s.note.starts_with(&prefix))
        {
            REAPPROVE.clone_into(&mut s.class);
            "deferred".clone_into(&mut s.status);
            s.note = format!(
                "{prefix}: a digest differs at the new name, so the row is not carried; the old row is left"
            );
            s.command = Some(format!("frob ack {} --reason \"<why>\"", r.new));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt::Write as _;

    // frob:ticket 01MANH32P6G0R2B7233HK93WQN
    fn lock(keys: &[&str]) -> LockFile {
        let head = "version = 2\ndigest_scheme = 2\n\n";
        let mut rows = String::new();
        for k in keys {
            write!(
                rows,
                "[[symbol]]\nidentity = \"{k}\"\nsymref = \"{k}\"\nsig = \"s\"\nbody = \"b\"\ndoc = \"d\"\nattr = \"\"\ncontract = \"\"\nacked_by = \"a\"\nacked_at = \"t\"\n\n"
            )
            .expect("write to a String");
        }
        LockFile::from_toml(&format!("{head}{rows}")).expect("lock")
    }

    // frob:tests crates/frob/src/refactor_symbol_lock.rs::plan_rows
    #[test]
    fn the_symbol_and_its_members_are_planned_inside_one_crate_only() {
        let l = lock(&["a.rs::T", "a.rs::T.new", "a.rs::Tx", "a.rs::f"]);
        let pairs: Vec<(String, String)> = plan_rows(&l, "a.rs::T", "b.rs::T", true)
            .into_iter()
            .map(|r| (r.old, r.new))
            .collect();
        assert_eq!(
            pairs,
            [
                ("a.rs::T".to_owned(), "b.rs::T".to_owned()),
                ("a.rs::T.new".to_owned(), "b.rs::T.new".to_owned()),
            ]
        );
        assert!(plan_rows(&l, "a.rs::T", "b.rs::T", false).is_empty());
    }

    // frob:tests crates/frob/src/refactor_symbol_lock.rs::plan_rows
    #[test]
    fn a_reviewed_row_is_never_planned() {
        let mut l = lock(&["a.rs::f"]);
        l.entries.get_mut("a.rs::f").expect("row").reviewer = Some("agent:x".to_owned());
        assert!(plan_rows(&l, "a.rs::f", "b.rs::f", true).is_empty());
    }

    // frob:tests crates/frob/src/refactor_symbol_lock.rs::mark_refused
    #[test]
    fn a_refused_row_becomes_a_reapprove_step_with_the_ack_command() {
        let rows = vec![Rekey {
            old: "a.rs::f".to_owned(),
            new: "b.rs::f".to_owned(),
        }];
        let mut s = steps(&rows, true, "again");
        assert_eq!(
            (s[0].class.as_str(), s[0].status.as_str()),
            ("rekey", "planned")
        );
        mark_refused(&mut s, &rows);
        assert_eq!(s[0].class, "reapprove");
        assert_eq!(
            s[0].command.as_deref(),
            Some("frob ack b.rs::f --reason \"<why>\"")
        );
    }
}
