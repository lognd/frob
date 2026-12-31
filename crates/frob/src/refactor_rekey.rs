//! `frob refactor move` slice R3: carry the path-keyed state of a pure move (`frob.lock` rows and the doc
//! section refs they bind, `frob-baseline.toml` keys) to the new path (docs/design/shared/refactoring.md).
//!
//! Nothing is attested here. A lock row keeps every recorded digest, `acked_by` and `acked_at`; only its key
//! changes, and only when the symbol's digests are equal before and after the move. A row whose digests would
//! change is refused. A baseline key is replaced only by the fingerprint of the same finding (same rule, same
//! message with the path moved) found by a full check of the moved tree; otherwise it is left alone.

// frob:ticket 01MAE6WB9Q2NH6E6AWH8634YZV

use std::collections::BTreeMap;
use std::path::Path;

use frob_ack::{Inputs, section_digest};
use gob_lock::LockFile;
use gob_rules::{Baseline, Finding, subject_of};
use gob_symbols::Symref;

use crate::refactor_target::Target;

/// One key that moves from `old` to `new`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rekey {
    /// The key before the move.
    pub old: String,
    /// The key after the move.
    pub new: String,
}

/// The lock keys a move re-keys: symbol rows and the doc section refs rows bind.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LockPlan {
    /// `[[symbol]]` rows whose key names the moved path.
    pub rows: Vec<Rekey>,
    /// `path#slug` refs bound by rows (their digests are section digests).
    pub refs: Vec<Rekey>,
}

impl LockPlan {
    /// Every key the plan touches, rows first.
    pub fn all(&self) -> impl Iterator<Item = &Rekey> {
        self.rows.iter().chain(&self.refs)
    }

    /// True when no key moves.
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty() && self.refs.is_empty()
    }
}

/// `key` after the move, or `None` when the move does not touch it.
pub fn moved_key(key: &str, target: &Target, to: &str) -> Option<String> {
    if !target.hits_key(key) {
        return None;
    }
    key.strip_prefix(target.path.as_str())
        .map(|rest| format!("{to}{rest}"))
}

/// The lock rows and doc refs a move of `target` to `to` re-keys.
pub fn lock_plan(lock: &LockFile, target: &Target, to: &str) -> LockPlan {
    let pair = |k: &str| {
        moved_key(k, target, to).map(|new| Rekey {
            old: k.to_owned(),
            new,
        })
    };
    let rows = lock.entries.keys().filter_map(|k| pair(k)).collect();
    let mut refs: Vec<Rekey> = lock
        .entries
        .values()
        .flat_map(|e| e.targets.iter())
        .filter_map(|t| pair(&t.target))
        .collect();
    refs.sort_by(|a, b| a.old.cmp(&b.old));
    refs.dedup();
    LockPlan { rows, refs }
}

/// The digests of every key in `keys` that resolves in `inputs`, as one comparable text per key.
pub fn probe(inputs: &Inputs, keys: &[&str]) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for key in keys {
        let Some(rec) = Symref::parse(key)
            .ok()
            .and_then(|s| inputs.graph.get(&s).cloned())
        else {
            continue;
        };
        let d = &rec.digests;
        let text = if key.contains('#') {
            section_digest(d).to_string()
        } else {
            format!("{} {} {} {} {}", d.sig, d.body, d.doc, d.attr, d.contract)
        };
        out.insert((*key).to_owned(), text);
    }
    out
}

/// The old keys of `plan`, for the probe taken before the move.
pub fn old_keys(plan: &LockPlan) -> Vec<&str> {
    plan.all().map(|r| r.old.as_str()).collect()
}

/// The new keys of `plan`, for the probe taken after the move.
pub fn new_keys(plan: &LockPlan) -> Vec<&str> {
    plan.all().map(|r| r.new.as_str()).collect()
}

/// The keys whose digests changed by the move: resolvable before, and missing or different after.
pub fn digest_changes(
    plan: &LockPlan,
    pre: &BTreeMap<String, String>,
    post: &BTreeMap<String, String>,
) -> Vec<String> {
    plan.all()
        .filter(|r| {
            pre.get(&r.old)
                .is_some_and(|was| post.get(&r.new) != Some(was))
        })
        .map(|r| format!("`{}` -> `{}`", r.old, r.new))
        .collect()
}

/// `plan` without the keys that did not resolve before the move (they stay as they are; `refactor list` calls them manual).
pub fn carried(plan: &LockPlan, pre: &BTreeMap<String, String>) -> LockPlan {
    let keep = |v: &[Rekey]| {
        v.iter()
            .filter(|r| pre.contains_key(&r.old))
            .cloned()
            .collect()
    };
    LockPlan {
        rows: keep(&plan.rows),
        refs: keep(&plan.refs),
    }
}

/// Who and when a rekey is logged under.
#[derive(Debug, Clone)]
pub struct Moved<'a> {
    /// `Name <email>` or `unknown`.
    pub actor: &'a str,
    /// RFC 3339 time.
    pub at: &'a str,
    /// The move, as the log's reason.
    pub reason: &'a str,
}

/// The lock with every carried key moved: keys change, digests and `acked_by` never do; each row move is logged.
///
/// # Errors
///
/// The key whose new name already holds a row.
pub fn rekeyed_lock(lock: &LockFile, plan: &LockPlan, who: &Moved<'_>) -> Result<LockFile, String> {
    let mut out = lock.clone();
    for r in &plan.rows {
        if !out.rename(&r.old, &r.new) {
            return Err(format!("`{}` already has a lock row", r.new));
        }
        out.log_rename(&r.old, &r.new, who.actor, who.at, who.reason);
    }
    for entry in out.entries.values_mut() {
        for t in &mut entry.targets {
            if let Some(r) = plan.refs.iter().find(|r| r.old == t.target) {
                t.target.clone_from(&r.new);
            }
        }
        entry.targets.sort_by(|a, b| a.target.cmp(&b.target));
    }
    Ok(out)
}

/// What became of one baseline key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BaselineMove {
    /// The rule.
    pub rule: String,
    /// The key before the move.
    pub old: String,
    /// The fingerprint of the same finding at the new path, when the check found it.
    pub new: Option<String>,
}

/// A finding of the moved tree: rule, one-line subject and fingerprint.
pub fn live_subjects(findings: &[Finding]) -> Vec<(String, String, String)> {
    findings
        .iter()
        .map(|f| (f.rule.to_string(), subject_of(f), f.fingerprint.to_hex()))
        .collect()
}

/// The baseline keys whose recorded subject names the moved path, each with the key of the same finding at the new path.
///
/// `live` is every finding of the moved tree (rule, subject, fingerprint); `relocate` rewrites a subject for the move.
pub fn baseline_moves(
    baseline: &Baseline,
    target: &Target,
    live: &[(String, String, String)],
    relocate: &dyn Fn(&str) -> String,
) -> Vec<BaselineMove> {
    let mut out = Vec::new();
    for (rule, table) in &baseline.rules {
        for key in &table.findings {
            let Some(subject) = table.subjects.get(key) else {
                continue;
            };
            if !subject.contains(target.path.as_str()) {
                continue;
            }
            let want = relocate(subject);
            let new = live
                .iter()
                .find(|(r, s, _)| r == rule && *s == want)
                .map(|(_, _, k)| k.clone());
            out.push(BaselineMove {
                rule: rule.clone(),
                old: key.clone(),
                new,
            });
        }
    }
    out
}

/// The baseline with every found key replaced by its new fingerprint; the subject text moves with it.
pub fn rekeyed_baseline(
    baseline: &Baseline,
    moves: &[BaselineMove],
    relocate: &dyn Fn(&str) -> String,
) -> Baseline {
    let mut out = baseline.clone();
    for m in moves {
        let (Some(new), Some(table)) = (&m.new, out.rules.get_mut(&m.rule)) else {
            continue;
        };
        table.findings.retain(|k| *k != m.old);
        table.findings.push(new.clone());
        table.findings.sort();
        table.findings.dedup();
        if let Some(subject) = table.subjects.remove(&m.old) {
            table.subjects.insert(new.clone(), relocate(&subject));
        }
    }
    out
}

// frob:ticket 01MB74P77QY3V2X2GYWAPFQMSR
/// Write the planned lock `edit` atomically; nothing when there is none.
pub(crate) fn write_lock_edit(edit: Option<&gob_fs::Edit>) -> Result<(), String> {
    match edit {
        Some(e) => gob_fs::commit_atomic(std::slice::from_ref(e)).map_err(|e| e.to_string()),
        None => Ok(()),
    }
}

/// The path of `root`'s lock file.
pub fn lock_path(root: &Path) -> std::path::PathBuf {
    root.join(gob_lock::file_name(frob_ack::PRODUCT))
}

#[cfg(test)]
mod tests {
    use super::*;
    use gob_lock::LockEntry;

    fn file(path: &str) -> Target {
        Target::parse(path, Path::new("no-such-root")).expect("target")
    }

    fn lock_with(keys: &[&str]) -> LockFile {
        let mut l = LockFile::default();
        for k in keys {
            l.entries
                .insert((*k).to_owned(), LockEntry::new("s", "b", "d", "me", "t"));
        }
        l
    }

    // frob:tests crates/frob/src/refactor_rekey.rs::lock_plan
    #[test]
    fn a_plan_covers_rows_under_the_path_and_not_a_longer_name() {
        let lock = lock_with(&["src/a.rs::f", "src/a.rs::T.new", "src/ab.rs::f"]);
        let plan = lock_plan(&lock, &file("src/a.rs"), "src/b.rs");
        let news: Vec<&str> = plan.rows.iter().map(|r| r.new.as_str()).collect();
        assert_eq!(news, ["src/b.rs::T.new", "src/b.rs::f"]);
    }

    // frob:tests crates/frob/src/refactor_rekey.rs::rekeyed_lock
    #[test]
    fn a_rekey_keeps_every_digest_and_the_original_attester() {
        let lock = lock_with(&["src/a.rs::f"]);
        let plan = lock_plan(&lock, &file("src/a.rs"), "src/b.rs");
        let who = Moved {
            actor: "mover",
            at: "now",
            reason: "move",
        };
        let out = rekeyed_lock(&lock, &plan, &who).expect("rekey");
        let was = &lock.entries["src/a.rs::f"];
        assert_eq!(out.entries.get("src/b.rs::f"), Some(was));
        assert!(!out.entries.contains_key("src/a.rs::f"));
    }

    // frob:tests crates/frob/src/refactor_rekey.rs::digest_changes
    #[test]
    fn a_changed_or_missing_digest_is_a_change_and_an_unresolved_key_is_not() {
        let lock = lock_with(&["a.rs::f", "a.rs::g", "a.rs::h"]);
        let plan = lock_plan(&lock, &file("a.rs"), "b.rs");
        let pre = BTreeMap::from([
            ("a.rs::f".into(), "1".into()),
            ("a.rs::g".into(), "2".into()),
        ]);
        let post = BTreeMap::from([
            ("b.rs::f".into(), "1".into()),
            ("b.rs::g".into(), "X".into()),
        ]);
        assert_eq!(
            digest_changes(&plan, &pre, &post),
            ["`a.rs::g` -> `b.rs::g`"]
        );
        assert_eq!(carried(&plan, &pre).rows.len(), 2);
    }

    // frob:tests crates/frob/src/refactor_rekey.rs::moved_key
    #[test]
    fn a_key_moves_only_under_the_target_path() {
        let t = file("src/a.rs");
        assert_eq!(
            moved_key("src/a.rs::f", &t, "src/b.rs").as_deref(),
            Some("src/b.rs::f")
        );
        assert_eq!(moved_key("src/ab.rs::f", &t, "src/b.rs"), None);
    }

    // frob:tests crates/frob/src/refactor_rekey.rs::old_keys
    // frob:tests crates/frob/src/refactor_rekey.rs::new_keys
    // frob:tests crates/frob/src/refactor_rekey.rs::LockPlan.all
    // frob:tests crates/frob/src/refactor_rekey.rs::LockPlan.is_empty
    #[test]
    fn a_plan_lists_old_and_new_keys_rows_first() {
        let rk = |o: &str, n: &str| Rekey {
            old: o.to_owned(),
            new: n.to_owned(),
        };
        let plan = LockPlan {
            rows: vec![rk("a::f", "b::f")],
            refs: vec![rk("a#s", "b#s")],
        };
        assert_eq!(old_keys(&plan), ["a::f", "a#s"]);
        assert_eq!(new_keys(&plan), ["b::f", "b#s"]);
        assert_eq!(plan.all().count(), 2);
        assert!(!plan.is_empty());
        assert!(LockPlan::default().is_empty());
    }

    // frob:tests crates/frob/src/refactor_rekey.rs::lock_path
    #[test]
    fn the_lock_lives_under_the_root() {
        let p = lock_path(Path::new("some/root"));
        assert_eq!(p, Path::new("some/root").join("frob.lock"));
    }

    fn table(findings: &[(&str, &str)]) -> Baseline {
        let mut t = gob_rules::RuleTable {
            tool: "frob".to_owned(),
            reason: "r".to_owned(),
            ticket: "t".to_owned(),
            findings: Vec::new(),
            subjects: BTreeMap::new(),
        };
        for (key, subject) in findings {
            t.findings.push((*key).to_owned());
            t.subjects.insert((*key).to_owned(), (*subject).to_owned());
        }
        let mut b = Baseline::default();
        b.rules.insert("DOC001".to_owned(), t);
        b
    }

    // frob:tests crates/frob/src/refactor_rekey.rs::baseline_moves
    // frob:tests crates/frob/src/refactor_rekey.rs::rekeyed_baseline
    #[test]
    fn a_baseline_key_follows_its_finding_and_an_unfound_one_stays() {
        let base = table(&[
            ("k1", "src/a.rs: x"),
            ("k2", "src/a.rs: y"),
            ("k3", "other.rs: z"),
        ]);
        let relocate = |s: &str| s.replace("src/a.rs", "src/b.rs");
        let live = vec![(
            "DOC001".to_owned(),
            "src/b.rs: x".to_owned(),
            "n1".to_owned(),
        )];
        let moves = baseline_moves(&base, &file("src/a.rs"), &live, &relocate);
        assert_eq!(
            moves,
            [
                BaselineMove {
                    rule: "DOC001".into(),
                    old: "k1".into(),
                    new: Some("n1".into())
                },
                BaselineMove {
                    rule: "DOC001".into(),
                    old: "k2".into(),
                    new: None
                },
            ]
        );
        let out = rekeyed_baseline(&base, &moves, &relocate);
        let t = &out.rules["DOC001"];
        assert_eq!(t.findings, ["k2", "k3", "n1"]);
        assert_eq!(t.subjects["n1"], "src/b.rs: x");
        assert!(!t.subjects.contains_key("k1"));
    }

    // frob:tests crates/frob/src/refactor_rekey.rs::live_subjects
    #[test]
    fn no_findings_give_no_live_subjects() {
        assert!(live_subjects(&[]).is_empty());
    }

    // frob:tests crates/frob/src/refactor_rekey.rs::probe
    #[test]
    fn probing_an_unreadable_root_resolves_no_key() {
        let dir = tempfile::tempdir().expect("tempdir");
        let inputs = Inputs::collect(dir.path()).expect("inputs of an empty repo");
        assert!(probe(&inputs, &["src/a.rs::f", "docs/a.md#s"]).is_empty());
    }
}
