//! Acceptance tests for gob-fix.
#![allow(missing_docs)]

use gob_fix::{
    Applicability, DropReason, Edit, FileOutcome, Fix, Mode, Snapshot, Tier, apply,
    apply_validated, plan,
};

fn edit(path: &str, s: usize, e: usize, r: &str) -> Edit {
    Edit {
        path: path.into(),
        start: s,
        end: e,
        replacement: r.into(),
    }
}
fn fix(rule: &str, edits: Vec<Edit>) -> Fix {
    Fix {
        rule: rule.into(),
        title: rule.into(),
        applicability: Applicability::Machine,
        edits,
    }
}

#[test]
fn overlap_first_wins_and_loser_reported() {
    let p = plan(
        vec![
            fix("B", vec![edit("a", 3, 8, "x")]),
            fix("A", vec![edit("a", 0, 5, "y")]),
        ],
        Tier::A,
    );
    assert_eq!(p.accepted.len(), 1);
    assert_eq!(p.accepted[0].rule, "A");
    assert_eq!(p.dropped.len(), 1);
    assert_eq!(p.dropped[0].fix.rule, "B");
    match &p.dropped[0].reason {
        DropReason::Overlap { winner_rule, edit } => {
            assert_eq!(winner_rule, "A");
            assert_eq!((edit.start, edit.end), (3, 8));
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn tier_gates_applicability() {
    let mut f = fix("M", vec![edit("a", 0, 1, "x")]);
    f.applicability = Applicability::MaybeIncorrect;
    assert_eq!(
        plan(vec![f.clone()], Tier::A).dropped[0].reason,
        DropReason::Tier
    );
    assert_eq!(plan(vec![f], Tier::B).accepted.len(), 1);
}

#[test]
fn dry_run_diff_equals_real_and_outside_bytes_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.txt");
    std::fs::write(&path, "hello wide world").unwrap();
    let mut snap = Snapshot::new();
    snap.record("a.txt", b"hello wide world");
    let p = plan(vec![fix("R", vec![edit("a.txt", 6, 10, "big")])], Tier::A);
    let dry = apply(&p, dir.path(), &snap, Mode::DryRun).unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "hello wide world");
    let real = apply(&p, dir.path(), &snap, Mode::Write).unwrap();
    assert_eq!(dry.diffs, real.diffs);
    assert_eq!(dry.journal, real.journal);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "hello big world");
}

#[test]
fn changed_file_is_refused_and_untouched() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.txt");
    std::fs::write(&path, "hello").unwrap();
    let mut snap = Snapshot::new();
    snap.record("a.txt", b"hello");
    std::fs::write(&path, "hello!").unwrap();
    let p = plan(vec![fix("R", vec![edit("a.txt", 0, 1, "J")])], Tier::A);
    let r = apply(&p, dir.path(), &snap, Mode::Write).unwrap();
    assert_eq!(r.files["a.txt"], FileOutcome::Stale);
    assert!(r.diffs.is_empty());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "hello!");
}

/// Parse-ish validator: braces must balance (stands in for a re-parse).
#[allow(clippy::naive_bytecount)]
fn balanced(_: &str, b: &[u8]) -> Result<(), String> {
    let (o, c) = (
        b.iter().filter(|x| **x == b'(').count(),
        b.iter().filter(|x| **x == b')').count(),
    );
    if o == c {
        Ok(())
    } else {
        Err(format!("unbalanced parens {o}/{c}"))
    }
}

const SRC: &str = "def f(\n    a,\n):\n    return a\n\ndef g():\n    return 1\n";

#[test]
fn shared_target_inserts_once_and_multiline_signature_survives() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("m.py"), SRC).unwrap();
    let mut snap = Snapshot::new();
    snap.record("m.py", SRC.as_bytes());
    let at = SRC.find("def g").unwrap();
    // Two production symbols share one test target: both propose the same insertion.
    let p = plan(
        vec![
            fix("TEST010", vec![edit("m.py", at, at, "# frob:tests t\n")]),
            fix("TEST010", vec![edit("m.py", at, at, "# frob:tests t\n")]),
        ],
        Tier::A,
    );
    assert_eq!(p.accepted.len(), 1);
    let r = apply_validated(&p, dir.path(), &snap, Mode::Write, &balanced).unwrap();
    assert_eq!(r.files["m.py"], FileOutcome::Rewritten);
    let out = std::fs::read_to_string(dir.path().join("m.py")).unwrap();
    assert_eq!(out.matches("frob:tests t").count(), 1);
    assert!(out.starts_with("def f(\n    a,\n):"));
}

#[test]
fn corrupting_rewrite_is_rolled_back_and_reported() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("m.py"), SRC).unwrap();
    let mut snap = Snapshot::new();
    snap.record("m.py", SRC.as_bytes());
    // Clobbers the multi-line signature's closing paren.
    let at = SRC.find("):").unwrap();
    let p = plan(
        vec![fix("TEST010", vec![edit("m.py", at, at + 1, "")])],
        Tier::A,
    );
    let r = apply_validated(&p, dir.path(), &snap, Mode::Write, &balanced).unwrap();
    assert!(matches!(r.files["m.py"], FileOutcome::RolledBack { .. }));
    assert!(r.diffs.is_empty() && r.journal.is_empty());
    assert_eq!(r.skipped, vec!["TEST010".to_owned()]);
    assert_eq!(
        std::fs::read_to_string(dir.path().join("m.py")).unwrap(),
        SRC
    );
}

// frob:ticket 01M9Q60VQFQEZP0SM24XSB73ZT
// frob:tests crates/gob-fix/src/plan.rs::plan
#[test]
fn planning_many_disjoint_fixes_is_not_quadratic() {
    // A quadratic plan over this many fixes needs ~5e10 comparisons (minutes); a linear or
    // log-linear one finishes far inside the generous bound, so the bound is not a flaky margin.
    let n = 300_000;
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let fixes: Vec<Fix> = (0..n)
            .map(|i| fix("R", vec![edit("min.css", i * 10, i * 10 + 7, "x")]))
            .collect();
        let _ = tx.send(plan(fixes, Tier::A).accepted.len());
    });
    let accepted = rx
        .recv_timeout(std::time::Duration::from_secs(60))
        .expect("planning disjoint fixes finished within the generous bound");
    assert_eq!(accepted, n);
}

// frob:tests crates/gob-fix/src/plan.rs::plan
#[test]
fn overlap_among_many_accepted_fixes_names_the_first_overlapped() {
    let mut fixes: Vec<Fix> = (0..50)
        .map(|i| fix("R", vec![edit("a", i * 10, i * 10 + 5, "x")]))
        .collect();
    fixes.push(fix(
        "Z",
        vec![edit("a", 1000, 1000, "ins"), edit("a", 102, 104, "y")],
    ));
    let p = plan(fixes, Tier::A);
    assert_eq!(p.accepted.len(), 50);
    assert_eq!(p.dropped.len(), 1);
    match &p.dropped[0].reason {
        DropReason::Overlap { winner_rule, edit } => {
            assert_eq!(winner_rule, "R");
            assert_eq!((edit.start, edit.end), (102, 104));
        }
        r => panic!("{r:?}"),
    }
}
