//! `frob refactor move` slice R4: carry `grimble.lock` rows and `[[approval]]` rows of a pure move to the new path.
//!
//! Same discipline as R3 (`refactor_rekey`): only a key changes. A `grimble.lock` row keeps its digests and
//! attester; an approval keeps its approver, fingerprint, claim and time and only its subject (`accept:PATH:RULE`)
//! names the new path. Every key is probed before the move and after the text edits; a changed digest or file
//! fingerprint refuses `E-REKEY-DIGEST` and the move is undone. A signed approval is never rewritten (its signature
//! covers the subject), and a key that did not resolve before the move stays `manual`.

// frob:ticket 01MAECVN1QC1N2DKZFSMVVVAMW

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use gob_lock::LockFile;

use crate::approve_cmd::split_accept;
use crate::refactor_rekey::{
    LockPlan, Rekey, carried, lock_path, lock_plan, moved_key, old_keys, probe,
};
use crate::refactor_target::Target;

/// Every key a move carries, and what its old keys resolved to before the move.
#[derive(Debug, Clone, Default)]
pub struct Carry {
    /// `frob.lock` symbol rows and doc refs.
    pub lock: LockPlan,
    /// `grimble.lock` symbol rows and doc refs.
    pub grimble: LockPlan,
    /// `frob.lock` approval subjects (`rows` only).
    pub approvals: LockPlan,
    /// Digest text per old key, for the keys that resolved before the move.
    pub pre: BTreeMap<String, String>,
}

impl Carry {
    /// True when no lock row and no approval moves.
    pub fn is_empty(&self) -> bool {
        self.lock.is_empty() && self.grimble.is_empty() && self.approvals.is_empty()
    }

    /// Every old key of every plan, for the plan digest.
    pub fn old_keys(&self) -> impl Iterator<Item = &str> {
        [&self.lock, &self.grimble, &self.approvals]
            .into_iter()
            .flat_map(|p| p.all().map(|r| r.old.as_str()))
    }
}

/// The path of `root`'s `grimble.lock`.
pub fn grimble_path(root: &Path) -> PathBuf {
    root.join(gob_lock::file_name("grimble"))
}

// frob:ticket 01MAECVN1QC1N2DKZFSMVVVAMW
/// The approval subjects a move re-keys: unsigned `accept:PATH:RULE` rows whose path is under the target.
pub fn approval_plan(lock: &LockFile, target: &Target, to: &str) -> LockPlan {
    let mut rows: Vec<Rekey> = lock
        .approvals
        .iter()
        .filter(|a| a.sig.is_none())
        .filter_map(|a| {
            let (path, rule) = split_accept(&a.subject)?;
            let new = moved_key(path, target, to)?;
            Some(Rekey {
                old: a.subject.clone(),
                new: format!("accept:{new}:{rule}"),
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

// frob:ticket 01MAECVN1QC1N2DKZFSMVVVAMW
/// The content fingerprint (what `frob approve` recorded) of the file each subject names, for the subjects that can be read.
pub fn approval_digests(root: &Path, subjects: &[&str]) -> BTreeMap<String, String> {
    subjects
        .iter()
        .filter_map(|s| {
            let (path, _) = split_accept(s)?;
            let bytes = std::fs::read(root.join(path)).ok()?;
            Some(((*s).to_owned(), blake3::hash(&bytes).to_hex().to_string()))
        })
        .collect()
}

// frob:ticket 01MAECVN1QC1N2DKZFSMVVVAMW
/// The lock with each planned approval subject renamed; every other field of the row is untouched.
pub fn rekeyed_approvals(lock: &LockFile, plan: &LockPlan) -> LockFile {
    let mut out = lock.clone();
    for row in &mut out.approvals {
        if let Some(r) = plan.rows.iter().find(|r| r.old == row.subject) {
            row.subject.clone_from(&r.new);
        }
    }
    out.approvals
        .sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
    out
}

// frob:ticket 01MAECVN1QC1N2DKZFSMVVVAMW
/// The keys of the three plans for a move of `from` to `to`, with the digests their old keys have now.
pub fn collect(root: &Path, from: &Target, to: &str) -> Carry {
    let load = |p: PathBuf| LockFile::load(&p).unwrap_or_default();
    let own = load(lock_path(root));
    let (lock, grimble) = (
        lock_plan(&own, from, to),
        lock_plan(&load(grimble_path(root)), from, to),
    );
    let approvals = approval_plan(&own, from, to);
    let mut pre = frob_ack::Inputs::collect(root)
        .map(|i| probe(&i, &[old_keys(&lock), old_keys(&grimble)].concat()))
        .unwrap_or_default();
    pre.extend(approval_digests(root, &old_keys(&approvals)));
    Carry {
        lock: carried(&lock, &pre),
        grimble: carried(&grimble, &pre),
        approvals: carried(&approvals, &pre),
        pre,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gob_lock::ApprovalEntry;
    use std::fmt::Write as _;

    fn row(subject: &str, sig: Option<&str>) -> ApprovalEntry {
        let mut text = format!(
            "subject = \"{subject}\"\nclass = \"accept\"\nfingerprint = \"f\"\nclaim = \"c\"\ndecision = \"approved\"\ntier = \"review\"\napproved_by = \"human:a@b\"\nassurance = \"claimed\"\nat = \"t\"\n"
        );
        if let Some(s) = sig {
            writeln!(text, "sig = \"{s}\"").expect("write to a String");
        }
        toml::from_str(&text).expect("approval row")
    }

    fn file(path: &str) -> Target {
        Target::parse(path, Path::new("no-such-root")).expect("target")
    }

    // frob:tests crates/frob/src/refactor_carry.rs::approval_plan
    #[test]
    fn an_unsigned_accept_under_the_path_is_planned_and_a_signed_or_other_one_is_not() {
        let lock = LockFile {
            approvals: vec![
                row("accept:src/a.rs:DOC001", None),
                row("accept:src/a.rs:CAP001", Some("s")),
                row("accept:src/ab.rs:DOC001", None),
                row("link:x:y", None),
            ],
            ..LockFile::default()
        };
        let plan = approval_plan(&lock, &file("src/a.rs"), "src/b.rs");
        let pairs: Vec<(&str, &str)> = plan
            .rows
            .iter()
            .map(|r| (r.old.as_str(), r.new.as_str()))
            .collect();
        assert_eq!(
            pairs,
            [("accept:src/a.rs:DOC001", "accept:src/b.rs:DOC001")]
        );
    }

    // frob:tests crates/frob/src/refactor_carry.rs::rekeyed_approvals
    #[test]
    fn a_rekeyed_approval_keeps_every_field_but_its_subject() {
        let lock = LockFile {
            approvals: vec![row("accept:src/a.rs:DOC001", None)],
            ..LockFile::default()
        };
        let plan = approval_plan(&lock, &file("src/a.rs"), "src/b.rs");
        let out = rekeyed_approvals(&lock, &plan);
        let mut want = lock.approvals[0].clone();
        want.subject = "accept:src/b.rs:DOC001".to_owned();
        assert_eq!(out.approvals, [want]);
    }

    // frob:tests crates/frob/src/refactor_carry.rs::grimble_path
    #[test]
    fn the_grimble_lock_lives_under_the_root() {
        assert_eq!(
            grimble_path(Path::new("some/root")),
            Path::new("some/root").join("grimble.lock")
        );
    }

    // frob:tests crates/frob/src/refactor_carry.rs::approval_digests
    #[test]
    fn an_approval_digest_is_the_content_hash_of_a_readable_file_only() {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::write(dir.path().join("a.rs"), b"fn f() {}").expect("write");
        let got = approval_digests(
            dir.path(),
            &["accept:a.rs:DOC001", "accept:gone.rs:DOC001", "link:x"],
        );
        assert_eq!(got.len(), 1);
        assert_eq!(
            got["accept:a.rs:DOC001"],
            blake3::hash(b"fn f() {}").to_hex().to_string()
        );
    }

    // frob:tests crates/frob/src/refactor_carry.rs::collect
    // frob:tests crates/frob/src/refactor_carry.rs::Carry.is_empty
    // frob:tests crates/frob/src/refactor_carry.rs::Carry.old_keys
    #[test]
    fn collecting_from_a_repo_with_no_state_carries_nothing() {
        let dir = tempfile::tempdir().expect("tempdir");
        let carry = collect(dir.path(), &file("src/a.rs"), "src/b.rs");
        assert!(carry.is_empty());
        assert_eq!(carry.old_keys().count(), 0);
    }

    // frob:tests crates/frob/src/refactor_carry.rs::Carry.old_keys
    #[test]
    fn old_keys_span_all_three_plans() {
        let plan = |o: &str| LockPlan {
            rows: vec![Rekey {
                old: o.to_owned(),
                new: "n".to_owned(),
            }],
            refs: Vec::new(),
        };
        let carry = Carry {
            lock: plan("a"),
            grimble: plan("b"),
            approvals: plan("c"),
            pre: BTreeMap::new(),
        };
        assert!(!carry.is_empty());
        assert_eq!(carry.old_keys().collect::<Vec<_>>(), ["a", "b", "c"]);
    }
}
