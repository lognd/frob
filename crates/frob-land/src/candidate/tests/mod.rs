use super::*;

fn sh(dir: &Path, args: &[&str]) -> String {
    let repo = Repo::discover(dir).expect("open");
    let mut full = vec!["-c", "user.name=t", "-c", "user.email=t@t"];
    full.extend_from_slice(args);
    let run = git(&repo, dir, &full).expect("git");
    assert!(run.ok(), "{args:?}: {}", run.text);
    run.text
}

/// A repo with `a.txt`/`b.txt` on main and one branch per `(name, file, content)`.
fn fixture(branches: &[(&str, &str, &str)]) -> (tempfile::TempDir, Repo, String) {
    let dir = tempfile::tempdir().expect("tempdir");
    let repo = Repo::init(dir.path()).expect("init");
    let p = dir.path();
    std::fs::write(p.join("a.txt"), "a\n").expect("a");
    std::fs::write(p.join("b.txt"), "b\n").expect("b");
    sh(p, &["add", "."]);
    sh(p, &["commit", "-m", "base"]);
    let base = sh(p, &["rev-parse", "HEAD"]);
    for (name, file, content) in branches {
        sh(p, &["checkout", "-b", name, &base]);
        std::fs::write(p.join(file), content).expect("write");
        sh(p, &["commit", "-am", name]);
    }
    sh(p, &["checkout", "--detach", &base]);
    (dir, repo, base)
}

#[test]
fn a_bare_directory_scope_overlaps_a_wildcard_scope_reaching_into_it() {
    // frob:ticket 01M9PY513YYE7T55SR2ZD1RGYS
    // frob:tests crates/frob-land/src/candidate.rs::scopes_overlap
    let s = |v: &[&str]| v.iter().map(|x| (*x).to_owned()).collect::<Vec<_>>();
    assert!(scopes_overlap(&s(&["crates/frob"]), &s(&["crates/*/Cargo.toml"])).unwrap());
    assert!(!scopes_overlap(&s(&["docs"]), &s(&["crates/*/Cargo.toml"])).unwrap());
}

// frob:ticket 01MBB3Q0MAEM6EM9QT4MXDN8DA
/// A new empty repository in a temp dir.
fn empty_repo() -> (tempfile::TempDir, Repo) {
    let dir = tempfile::tempdir().expect("tempdir");
    let repo = Repo::init(dir.path()).expect("init");
    (dir, repo)
}

// frob:ticket 01MBB3Q0MAEM6EM9QT4MXDN8DA
/// Commit everything in `p` as the base and return its id.
fn commit_base(p: &Path) -> String {
    sh(p, &["add", "."]);
    sh(p, &["commit", "-m", "base"]);
    sh(p, &["rev-parse", "HEAD"])
}

// frob:ticket 01MBB3Q0MAEM6EM9QT4MXDN8DA
/// Branches `ticket-x` and `ticket-z` off `base`, each changing its own file and writing `body(name)` to the shared file.
fn diverge(
    p: &Path,
    base: &str,
    shared: &str,
    body: impl Fn(&str) -> String,
) -> [CandidateMember; 2] {
    for (name, file) in [("ticket-x", "a.txt"), ("ticket-z", "b.txt")] {
        sh(p, &["checkout", "-b", name, base]);
        std::fs::write(p.join(file), "changed\n").expect("write");
        std::fs::write(p.join(shared), body(name)).expect("shared");
        sh(p, &["commit", "-am", name]);
    }
    sh(p, &["checkout", "--detach", base]);
    [member(p, "x", "a.txt"), member(p, "z", "b.txt")]
}

fn member(dir: &Path, handle: &str, file: &str) -> CandidateMember {
    let branch = format!("ticket-{handle}");
    CandidateMember {
        handle: handle.to_owned(),
        oid: sh(dir, &["rev-parse", &branch]),
        branch,
        scope: vec![file.to_owned()],
    }
}

fn refs(dir: &Path) -> String {
    sh(dir, &["for-each-ref", "refs/frob/train/"])
}

// frob:ticket 01M5EBD69XGVCXJST8HDSMXVR6
// frob:tests crates/frob-land/src/candidate.rs::verify_member
// frob:tests crates/frob-land/src/candidate.rs::merge_all
#[test]
fn a_stacked_successor_keeps_its_hunks_in_the_train_candidate_after_its_base_squash_lands() {
    let (dir, repo, _) = fixture(&[]);
    let p = dir.path();
    std::fs::write(p.join("m.txt"), "a\nb\nc\nd\ne\nf\n").expect("write");
    sh(p, &["add", "m.txt"]);
    sh(p, &["commit", "-m", "m"]);
    let base = sh(p, &["rev-parse", "HEAD"]);
    sh(p, &["checkout", "-b", "ticket-a1", &base]);
    std::fs::write(p.join("m.txt"), "a\nB1\nc\nd\ne\nf\n").expect("write");
    sh(p, &["commit", "-am", "a1"]);
    sh(p, &["checkout", "-b", "ticket-a2"]);
    std::fs::write(p.join("m.txt"), "a\nB1\nc\nd\ne2\nf\n").expect("write");
    sh(p, &["commit", "-am", "a2 feature"]);
    // The base squash-lands A1 (a detached commit on top of `base`).
    sh(p, &["checkout", "--detach", &base]);
    sh(p, &["merge", "--squash", "ticket-a1"]);
    sh(p, &["commit", "-m", "a1 squashed"]);
    let squashed = sh(p, &["rev-parse", "HEAD"]);
    let ms = [member(p, "a2", "m.txt")];
    let c = build_candidate(&repo, p, "t1", &squashed, &ms).expect("build");
    assert_eq!(c.merged, ["a2"], "{:?}", c.skipped);
    let tree = sh(p, &["show", &format!("{}:m.txt", c.oid)]);
    assert!(tree.contains("e2"), "{tree}");
}

// frob:ticket 01M4Z1MYPEJ6HDVBJVPDVHR8MA
// frob:tests crates/frob-land/src/candidate.rs::build_candidate
// frob:tests crates/frob-land/src/candidate.rs::Candidate.checkout
#[test]
fn a_conflicting_branch_is_skipped_and_the_rest_merged() {
    let (dir, repo, base) = fixture(&[
        ("ticket-x", "a.txt", "x\n"),
        ("ticket-y", "a.txt", "y\n"),
        ("ticket-z", "b.txt", "z\n"),
    ]);
    let ms = [
        member(dir.path(), "x", "a.txt"),
        member(dir.path(), "y", "a.txt"),
        member(dir.path(), "z", "b.txt"),
    ];
    let c = build_candidate(&repo, dir.path(), "t1", &base, &ms).expect("build");
    assert_eq!(c.merged, ["x", "z"]);
    assert_eq!(c.skipped.len(), 1);
    assert_eq!(c.skipped[0].handle, "y");
    assert_eq!(sh(dir.path(), &["rev-parse", c.ref_name()]), c.oid);
    assert_eq!(sh(dir.path(), &["show", &format!("{}:b.txt", c.oid)]), "z");
    assert_eq!(sh(dir.path(), &["show", &format!("{}:a.txt", c.oid)]), "x");
    let checkout = Candidate::checkout(&c);
    assert_eq!(
        std::fs::read_to_string(checkout.join("b.txt"))
            .expect("read")
            .replace("\r\n", "\n"),
        "z\n",
        "the train checkout sits at the candidate commit"
    );
}

// frob:ticket 01M4Z1MYPEJ6HDVBJVPDVHR8MA
// frob:tests crates/frob-land/src/candidate.rs::partition_trains
#[test]
fn overlapping_scopes_go_to_separate_trains() {
    let mk = |h: &str, g: &str| CandidateMember {
        handle: h.to_owned(),
        branch: format!("ticket-{h}"),
        oid: String::new(),
        scope: vec![g.to_owned()],
    };
    let ms = vec![mk("x", "src/a.rs"), mk("y", "src/**"), mk("z", "docs/b.md")];
    let trains = partition_trains(ms).expect("partition");
    let names: Vec<Vec<&str>> = trains
        .iter()
        .map(|t| t.iter().map(|m| m.handle.as_str()).collect())
        .collect();
    assert_eq!(names, [vec!["x", "z"], vec!["y"]]);
}

// frob:ticket 01M4Z1MYPEJ6HDVBJVPDVHR8MA
// frob:tests crates/frob-land/src/candidate.rs::build_candidate
#[test]
fn disjoint_branches_merge_and_the_ref_goes_on_drop() {
    let (dir, repo, base) = fixture(&[("ticket-x", "a.txt", "x\n"), ("ticket-z", "b.txt", "z\n")]);
    let ms = [
        member(dir.path(), "x", "a.txt"),
        member(dir.path(), "z", "b.txt"),
    ];
    let c = build_candidate(&repo, dir.path(), "t2", &base, &ms).expect("build");
    assert_eq!(c.merged, ["x", "z"]);
    assert!(refs(dir.path()).contains("refs/frob/train/t2"));
    drop(c);
    assert_eq!(refs(dir.path()), "");
}

// frob:ticket 01M4Z1MYPEJ6HDVBJVPDVHR8MA
// frob:tests crates/frob-land/src/candidate.rs::build_candidate
#[test]
fn a_failure_leaves_no_temp_ref() {
    let (dir, repo, _base) = fixture(&[("ticket-x", "a.txt", "x\n")]);
    let ms = [member(dir.path(), "x", "a.txt")];
    let err = build_candidate(
        &repo,
        dir.path(),
        "t3",
        "deadbeefdeadbeefdeadbeefdeadbeefdeadbeef",
        &ms,
    );
    assert!(err.is_err());
    assert_eq!(refs(dir.path()), "");
}

// frob:ticket 01M93G1T86BKJHB6WPSF72BEMA
// frob:tests crates/frob-land/src/candidate.rs::reset_candidate
#[test]
fn a_failed_candidate_reset_is_an_error() {
    let (dir, repo, _base) = fixture(&[(
        "ticket-x", "a.txt", "x
",
    )]);
    let m = member(dir.path(), "x", "a.txt");
    let missing = "a".repeat(40);
    let err = reset_candidate(&repo, dir.path(), &missing, &m).expect_err("no such commit");
    assert!(err.to_string().contains("could not reset"), "{err}");
}

// frob:ticket 01M4Z1MYPEJ6HDVBJVPDVHR8MA
// frob:tests crates/frob-land/src/candidate.rs::moved_branch
#[test]
fn a_branch_that_moved_since_enqueue_is_skipped() {
    let (dir, repo, base) = fixture(&[("ticket-x", "a.txt", "x\n")]);
    let m = member(dir.path(), "x", "a.txt");
    sh(dir.path(), &["checkout", "ticket-x"]);
    std::fs::write(dir.path().join("a.txt"), "x2\n").expect("write");
    sh(dir.path(), &["commit", "-am", "more"]);
    sh(dir.path(), &["checkout", "--detach", &base]);
    let c = build_candidate(&repo, dir.path(), "t4", &base, &[m]).expect("build");
    assert!(c.merged.is_empty());
    assert!(c.skipped[0].reason.contains("moved since enqueue"));
    assert_eq!(c.oid, base);
}

// frob:ticket 01M4Z1MYPEJ6HDVBJVPDVHR8MA
// frob:tests crates/frob-land/src/candidate.rs::merge_one
#[test]
fn disjoint_tickets_that_both_change_cargo_lock_merge() {
    let (dir, repo) = empty_repo();
    let p = dir.path();
    std::fs::write(
        p.join("frob.toml"),
        "[lease]\nshared_files = [\"Cargo.lock\"]\n",
    )
    .expect("toml");
    std::fs::write(
        p.join("Cargo.toml"),
        "[package]\nname = \"p\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[lib]\npath = \"l.rs\"\n",
    )
    .expect("manifest");
    std::fs::write(p.join("l.rs"), "").expect("lib");
    std::fs::write(
        p.join("Cargo.lock"),
        "# base\nversion = 4\n\n[[package]]\nname = \"p\"\nversion = \"0.1.0\"\n",
    )
    .expect("lock");
    std::fs::write(p.join("a.txt"), "a\n").expect("a");
    std::fs::write(p.join("b.txt"), "b\n").expect("b");
    let base = commit_base(p);
    let ms = diverge(p, &base, "Cargo.lock", |name| {
        format!("# {name}\nversion = 4\n\n[[package]]\nname = \"p\"\nversion = \"0.1.0\"\n")
    });
    let c = build_candidate(&repo, p, "t5", &base, &ms).expect("build");
    assert_eq!(c.merged, ["x", "z"], "{:?}", c.skipped);
}

// frob:ticket 01M51CKG5T7817RJXJ57H020EB
// frob:tests crates/frob-land/src/candidate.rs::merge_one
#[test]
fn a_generated_file_conflict_is_regenerated_not_a_plain_conflict() {
    let (dir, repo) = empty_repo();
    let p = dir.path();
    std::fs::create_dir_all(p.join("docs/reference")).expect("dirs");
    std::fs::write(p.join("docs/reference/g.md"), "base\n").expect("g");
    std::fs::write(p.join("a.txt"), "a\n").expect("a");
    std::fs::write(p.join("b.txt"), "b\n").expect("b");
    let base = commit_base(p);
    let ms = diverge(p, &base, "docs/reference/g.md", |name| format!("{name}\n"));
    let c = build_candidate(&repo, p, "t6", &base, &ms).expect("build");
    // The conflict is classified as regenerable; with no `cargo dev` in this repo the
    // regeneration itself fails, which names the generator rather than a bare conflict.
    assert_eq!(c.merged, ["x"]);
    assert!(
        c.skipped[0].reason.contains("cargo dev gen all"),
        "{:?}",
        c.skipped
    );
}

// frob:ticket 01M66JP3Y9AHPNPNK5S9ZHTAS8
// frob:tests crates/frob-land/src/candidate.rs::Candidate.prune_baseline
#[test]
fn a_train_candidate_prunes_dead_baseline_keys_and_advances_its_ref() {
    let dead = "0".repeat(64);
    let live = "1".repeat(64);
    let (dir, repo, base) = fixture(&[("ticket-A", "a.txt", "a2\n")]);
    let p = dir.path();
    let text = format!(
        "version = 2\n\n[frob.DOC001]\nreason = \"r\"\nticket = \"~T1\"\nfindings = [\"{dead}\", \"{live}\"]\n"
    );
    sh(p, &["checkout", "-q", "ticket-A"]);
    std::fs::write(p.join("frob-baseline.toml"), &text).expect("baseline");
    sh(p, &["add", "."]);
    sh(p, &["commit", "-m", "baseline"]);
    sh(p, &["checkout", "--detach", &base]);
    let mut c = build_candidate(&repo, p, "t", &base, &[member(p, "A", "a.txt")]).unwrap();
    let before = c.oid.clone();
    let input = gob_rules::PruneInput {
        live: std::iter::once(live.clone()).collect(),
        evaluated: std::iter::once("DOC001".to_owned()).collect(),
        full_run: true,
        ..gob_rules::PruneInput::default()
    };
    let report = c.prune_baseline(&repo, &base, &input).unwrap().unwrap();
    assert_eq!(report.removed.len(), 1);
    assert_ne!(c.oid, before);
    assert_eq!(sh(p, &["rev-parse", c.ref_name()]), c.oid);
    let shown = sh(p, &["show", &format!("{}:frob-baseline.toml", c.oid)]);
    assert!(shown.contains(&live) && !shown.contains(&dead));
    assert!(c.prune_baseline(&repo, &base, &input).unwrap().is_none());
}
