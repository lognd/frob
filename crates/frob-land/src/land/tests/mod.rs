use super::*;

// frob:ticket 01M9TY88AM57NQMH2P8MKPF1NF
// frob:tests crates/frob-land/src/land.rs::redirected_ref
#[test]
fn a_committed_ref_differing_from_the_invoking_one_is_a_redirect() {
    let toml = "[tickets]\nref = \"refs/heads/main\"\n";
    assert_eq!(
        redirected_ref(toml, "refs/heads/dev").as_deref(),
        Some("refs/heads/main")
    );
    assert!(redirected_ref(toml, "refs/heads/main").is_none());
    assert!(redirected_ref("", "refs/heads/dev").is_none());
}

fn run_git(repo: &Repo, dir: &Path, args: &[&str]) {
    let run = git(repo, dir, args).expect("spawn git");
    assert!(run.ok(), "git {args:?}: {}", run.text);
}

/// Overwrite `m.txt` under `d` with `body`.
fn write_m(d: &Path, body: &str) {
    std::fs::write(d.join("m.txt"), body).expect("write");
}

// frob:ticket 01MBB3Q0MAEM6EM9QT4MXDN8DA
/// A fresh repo in a temp dir with a committer identity, on a new `dev` branch.
fn dev_fixture() -> (tempfile::TempDir, Repo) {
    let tmp = tempfile::tempdir().expect("tempdir");
    let repo = Repo::init(tmp.path()).expect("init");
    let d = tmp.path();
    run_git(&repo, d, &["config", "user.name", "T"]);
    run_git(&repo, d, &["config", "user.email", "t@example.com"]);
    run_git(&repo, d, &["checkout", "-q", "-b", "dev"]);
    (tmp, repo)
}

/// A repo with `dev` at c1, `feat` one commit ahead, and a tag also named `feat` at c1; `feat` is checked out.
fn shadowed_branch_fixture() -> (tempfile::TempDir, Repo) {
    let (tmp, repo) = dev_fixture();
    let d = tmp.path();
    write_m(
        d, "one
",
    );
    run_git(&repo, d, &["add", "m.txt"]);
    run_git(&repo, d, &["commit", "-q", "-m", "c1"]);
    run_git(&repo, d, &["tag", "feat"]);
    run_git(&repo, d, &["checkout", "-q", "-b", "feat"]);
    write_m(
        d, "two
",
    );
    run_git(&repo, d, &["commit", "-q", "-am", "c2"]);
    (tmp, repo)
}

// frob:ticket 01M9GM7R26RVVRAHX5KET28JAF
// frob:tests crates/frob-land/src/land.rs::remove_aside
#[test]
fn remove_aside_deletes_a_directory_tree_and_tolerates_an_absent_one() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("wt.removing");
    std::fs::create_dir_all(dir.join("sub")).unwrap();
    std::fs::write(dir.join("sub").join("f.txt"), b"x").unwrap();
    remove_aside(&dir);
    assert!(!dir.exists());
    remove_aside(&dir);
}

// frob:ticket 01M9735GQWZN0SAEA5AZG5DX6G
// frob:tests crates/frob-land/src/land.rs::behind_origin_notice
#[test]
fn a_base_behind_origin_warns_and_one_that_has_it_all_does_not() {
    let (tmp, repo) = shadowed_branch_fixture();
    let d = tmp.path();
    assert!(
        behind_origin_notice(&repo, "dev", false).is_none(),
        "no origin"
    );
    run_git(&repo, d, &["remote", "add", "origin", "../nowhere.git"]);
    // Reopen: the first handle holds the config it read before the remote existed.
    let repo = Repo::discover(d).expect("reopen");
    run_git(
        &repo,
        d,
        &["update-ref", "refs/remotes/origin/dev", "refs/heads/feat"],
    );
    let warn = behind_origin_notice(&repo, "dev", false).expect("dev lacks c2");
    assert!(warn.contains("git pull origin dev"), "{warn}");
    run_git(
        &repo,
        d,
        &["update-ref", "refs/remotes/origin/dev", "refs/heads/dev"],
    );
    assert!(behind_origin_notice(&repo, "dev", false).is_none());
}

// frob:ticket 01M93G1S1A9TV1NEE1DTTK0PYT
// frob:tests crates/frob-land/src/land.rs::reset_branch_to
#[test]
fn a_failed_reset_of_the_ticket_branch_is_an_error() {
    let (tmp, repo) = shadowed_branch_fixture();
    let missing = Oid::from_hex(&[b'a'; 40]).expect("hex");
    let err = reset_branch_to(&repo, tmp.path(), missing).expect_err("no such commit");
    assert!(err.to_string().contains("could not reset"), "{err}");
}

// frob:tests crates/frob-land/src/land.rs::branch_ref
#[test]
fn advance_publishes_the_branch_not_a_tag_of_the_same_name() {
    let (tmp, repo) = shadowed_branch_fixture();
    let publish = Publish {
        repo: &repo,
        wt: &repo,
        primary: tmp.path(),
        base: "dev",
        branch: "feat",
        handle: "~X",
    };
    let oid = publish.advance(false, || Ok(())).expect("advance");
    let tip = repo.rev_parse(&branch_ref("feat")).expect("feat tip");
    assert_eq!(oid, tip);
    assert_eq!(repo.rev_parse(&base_ref("dev")).expect("dev"), tip);
}

// frob:tests crates/frob-land/src/land.rs::delete_merged_branch
#[test]
fn a_branch_checked_out_in_a_worktree_is_not_deleted() {
    let (tmp, repo) = shadowed_branch_fixture();
    let tip = repo.rev_parse(&branch_ref("feat")).expect("feat tip");
    let mut warnings = Vec::new();
    assert!(!delete_merged_branch(
        &repo,
        tmp.path(),
        "feat",
        tip,
        &mut warnings
    ));
    assert_eq!(repo.rev_parse(&branch_ref("feat")).ok(), Some(tip));
}

// frob:tests crates/frob-land/src/land.rs::delete_merged_branch
#[test]
fn keeping_a_branch_a_worktree_holds_is_a_warning() {
    let (tmp, repo) = shadowed_branch_fixture();
    let tip = repo.rev_parse(&branch_ref("feat")).expect("feat tip");
    let mut warnings = Vec::new();
    delete_merged_branch(&repo, tmp.path(), "feat", tip, &mut warnings);
    assert_eq!(warnings.len(), 1);
    assert!(warnings[0].contains("checked out"), "{warnings:?}");
}

// frob:tests crates/frob-land/src/land.rs::delete_merged_branch
#[test]
fn a_branch_no_worktree_holds_is_deleted_at_its_tip() {
    let (tmp, repo) = shadowed_branch_fixture();
    run_git(&repo, tmp.path(), &["checkout", "-q", "dev"]);
    let tip = repo.rev_parse(&branch_ref("feat")).expect("feat tip");
    assert_feat_deleted(&repo, &repo, tmp.path(), tip);
}

// frob:tests crates/frob-land/src/land.rs::delete_merged_branch
#[test]
fn a_worktree_renamed_aside_no_longer_holds_its_branch() {
    let (tmp, repo) = shadowed_branch_fixture();
    run_git(&repo, tmp.path(), &["checkout", "-q", "dev"]);
    let wt = tmp.path().join("wt");
    let wt_arg = Shown::with_home(&wt, None).to_string();
    run_git(
        &repo,
        tmp.path(),
        &["worktree", "add", "-q", &wt_arg, "feat"],
    );
    std::fs::rename(&wt, tmp.path().join("wt.removing")).expect("rename aside");
    let tip = repo.rev_parse(&branch_ref("feat")).expect("feat tip");
    assert_feat_deleted(&repo, &repo, tmp.path(), tip);
}

// frob:tests crates/frob-land/src/land.rs::delete_merged_branch
#[test]
fn a_handle_opened_in_the_removed_worktree_still_deletes_the_branch() {
    let (tmp, repo) = shadowed_branch_fixture();
    run_git(&repo, tmp.path(), &["checkout", "-q", "dev"]);
    let wt = tmp.path().join("wt");
    let wt_arg = Shown::with_home(&wt, None).to_string();
    run_git(
        &repo,
        tmp.path(),
        &["worktree", "add", "-q", &wt_arg, "feat"],
    );
    let inside = Repo::discover(&wt).expect("discover in worktree");
    std::fs::rename(&wt, tmp.path().join("wt.removing")).expect("rename aside");
    run_git(&repo, tmp.path(), &["worktree", "prune"]);
    let tip = repo.rev_parse(&branch_ref("feat")).expect("feat tip");
    assert_feat_deleted(&inside, &repo, tmp.path(), tip);
}

#[test]
fn branch_ref_names_the_heads_namespace() {
    assert_eq!(branch_ref("ticket/x"), "refs/heads/ticket/x");
}

// frob:ticket 01MBB3Q0MAEM6EM9QT4MXDN8DA
/// A fresh repo under `tmp/repo` on `main` with one empty root commit.
fn rooted_main_fixture() -> (tempfile::TempDir, std::path::PathBuf, Repo) {
    let tmp = tempfile::tempdir().expect("tempdir");
    let dir = tmp.path().join("repo");
    std::fs::create_dir(&dir).expect("mkdir");
    let repo = Repo::init(&dir).expect("init");
    run_git(&repo, &dir, &["symbolic-ref", "HEAD", "refs/heads/main"]);
    run_git(&repo, &dir, &["config", "user.name", "T"]);
    run_git(&repo, &dir, &["config", "user.email", "t@example.com"]);
    run_git(
        &repo,
        &dir,
        &["commit", "-q", "--allow-empty", "-m", "root"],
    );
    (tmp, dir, repo)
}

// frob:ticket 01MBB3Q0MAEM6EM9QT4MXDN8DA
/// `delete_merged_branch` through `via` removes `feat` (checked on `repo`) at `tip` with no warning.
fn assert_feat_deleted(via: &Repo, repo: &Repo, dir: &Path, tip: Oid) {
    let mut warnings = Vec::new();
    assert!(delete_merged_branch(via, dir, "feat", tip, &mut warnings));
    assert!(repo.rev_parse(&branch_ref("feat")).is_err());
    assert!(warnings.is_empty(), "{warnings:?}");
}

/// A stacked successor whose base squash-landed, in a fresh repo: `dev` carries A1 squashed, HEAD is A2.
fn stacked_fixture() -> (tempfile::TempDir, Repo) {
    let (tmp, repo) = dev_fixture();
    let d = tmp.path();
    write_m(d, "a\nb\nc\nd\ne\nf\n");
    run_git(&repo, d, &["add", "m.txt"]);
    run_git(&repo, d, &["commit", "-q", "-m", "base"]);
    run_git(&repo, d, &["checkout", "-q", "-b", "a1"]);
    write_m(d, "a\nB1\nc\nd\ne\nf\n");
    run_git(&repo, d, &["commit", "-q", "-am", "a1"]);
    run_git(&repo, d, &["checkout", "-q", "-b", "a2"]);
    write_m(d, "a\nB1\nc\nd\ne2\nf\n");
    run_git(&repo, d, &["commit", "-q", "-am", "a2 feature"]);
    run_git(&repo, d, &["checkout", "-q", "dev"]);
    run_git(&repo, d, &["merge", "-q", "--squash", "a1"]);
    run_git(&repo, d, &["commit", "-q", "-m", "a1 squashed"]);
    run_git(&repo, d, &["checkout", "-q", "a2"]);
    (tmp, repo)
}

// frob:ticket 01M5EBD69XGVCXJST8HDSMXVR6
// frob:tests crates/frob-land/src/land.rs::verify_merge_kept_hunks
#[test]
fn the_stale_retry_merge_keeps_a_stacked_successors_hunks() {
    let (tmp, repo) = stacked_fixture();
    let d = tmp.path();
    let pre = repo.head().expect("head").oid;
    let how = merge_base_in(&repo, d, "dev", "~X").expect("merge");
    assert_eq!(how, "merged");
    verify_merge_kept_hunks(&repo, d, "dev", "~X", pre).expect("clean merge passes the check");
    let text = std::fs::read_to_string(d.join("m.txt")).expect("read");
    assert!(text.contains("e2"), "{text}");
}

/// Merge `dev` into the current branch but resolve m.txt to dev's copy, dropping the successor's hunks.
fn lossy_merge(repo: &Repo, d: &Path) {
    run_git(repo, d, &["merge", "-q", "--no-edit", "-s", "ours", "dev"]);
    run_git(repo, d, &["checkout", "dev", "--", "m.txt"]);
    run_git(repo, d, &["commit", "-q", "--amend", "--no-edit"]);
}

// frob:ticket 01M7ATYETF63DD8V49QW6C7VZ0
// frob:tests crates/frob-land/src/land.rs::verify_merge_kept_hunks
#[test]
fn a_refused_merge_is_undone_so_the_retry_is_refused_again() {
    let (tmp, repo) = stacked_fixture();
    let d = tmp.path();
    let pre = repo.head().expect("head").oid;
    let dev = repo.merge_base("dev", "dev").expect("dev");
    for attempt in 1..=2 {
        lossy_merge(&repo, d);
        let err = verify_merge_kept_hunks(&repo, d, "dev", "~X", pre).expect_err("drop");
        let code = err.refusal().map(|r| r.code.clone());
        assert_eq!(code.as_deref(), Some("E-LAND-HUNKS-DROPPED"), "{attempt}");
        assert_eq!(repo.head().expect("head").oid, pre, "reset to pre");
        assert_ne!(
            repo.merge_base("dev", "HEAD").expect("mb"),
            dev,
            "the base must not read as already merged on retry"
        );
    }
}

// frob:ticket 01M5CW03RV49WAJZQ1B76X0RQ0
// frob:tests crates/frob-land/src/land.rs::push_ledger
#[test]
fn push_ledger_pushes_only_the_orphan_branch_and_warns_on_failure() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let repo_dir = tmp.path().join("repo");
    let origin = tmp.path().join("origin.git");
    std::fs::create_dir(&repo_dir).expect("mkdir");
    let repo = Repo::init(&repo_dir).expect("init");
    run_git(&repo, tmp.path(), &["init", "-q", "--bare", "origin.git"]);
    run_git(
        &repo,
        &repo_dir,
        &["symbolic-ref", "HEAD", "refs/heads/frob-tickets"],
    );
    run_git(&repo, &repo_dir, &["config", "user.name", "T"]);
    run_git(&repo, &repo_dir, &["config", "user.email", "t@example.com"]);
    run_git(
        &repo,
        &repo_dir,
        &["commit", "-q", "--allow-empty", "-m", "ledger"],
    );
    let orphan = frob_ledger::LedgerConfig {
        mode: RefMode::Orphan,
        ..frob_ledger::LedgerConfig::default()
    };
    let mut warnings = Vec::new();

    // Not orphan: nothing to push, so success without touching the remote.
    assert!(push_ledger(
        &repo,
        &frob_ledger::LedgerConfig::default(),
        &mut warnings
    ));
    // Orphan with no origin: a warning, not an error.
    assert!(!push_ledger(&repo, &orphan, &mut warnings));
    assert!(
        warnings[0].contains("W-LAND-LEDGER-PENDING"),
        "{warnings:?}"
    );

    run_git(
        &repo,
        &repo_dir,
        &["remote", "add", "origin", "../origin.git"],
    );
    assert!(push_ledger(&repo, &orphan, &mut warnings));
    let out = git(&repo, &origin, &["rev-parse", "frob-tickets"]).expect("spawn git");
    assert!(out.ok(), "origin has the ledger branch: {}", out.text);
}

// frob:ticket 01M9W2VQGYSXW94JAV0CKHG3S2
// frob:ticket 01MA0G54B06MTF25BDSBQRPKYH
// frob:tests crates/frob-land/src/land.rs::baseline_hint
// frob:tests crates/frob-land/src/ratchet.rs::BaselineUse.describe
#[test]
fn a_red_refusal_names_the_baseline_land_applied_and_what_it_never_honours() {
    assert_eq!(baseline_hint(false, None, "main"), "");
    let hint = baseline_hint(true, None, "main");
    assert!(hint.contains("each table this branch adopts with `frob baseline adopt`"));
    assert!(hint.contains("never keys this branch adds to a table main already has (BASE001)"));
    assert!(hint.contains("`frob rule dismiss` does not unblock land"));
    let mut used = ratchet::BaselineUse {
        from: "main".to_owned(),
        keys: 20,
        muted: 3,
        adopted: Vec::new(),
        adopted_keys: 0,
    };
    let hint = baseline_hint(true, Some(&used), "main");
    assert!(hint.contains("applied the 20 key(s) of frob-baseline.toml on main, muting 3"));
    let only_base = baseline_hint(false, Some(&used), "main");
    assert!(only_base.contains("applied the 20 key(s)") && !only_base.contains("note:"));
    used.adopted = vec!["DOC001".to_owned()];
    used.adopted_keys = 2;
    let hint = baseline_hint(true, Some(&used), "main");
    assert!(
        hint.contains("and the 2 key(s) of the table(s) DOC001 adopted on this ticket branch"),
        "{hint}"
    );
}

fn note(rule: &str, message: &str) -> ratchet::FindingNote {
    ratchet::FindingNote {
        fingerprint: "f".to_owned(),
        rule: rule.to_owned(),
        path: None,
        message: message.to_owned(),
    }
}

// frob:ticket 01M4HKDJDC1ZMQRHY83TFM9EYJ
// frob:tests crates/frob-land/src/land.rs::timeout_refusal
#[test]
fn a_tool_stage_timeout_refusal_is_retryable_and_says_to_rerun() {
    let new = vec![note(
        "TOOL001",
        "tool stage `cov` (cargo) timed out after 900s",
    )];
    assert!(is_timeout_only(&new));
    let LandError::Refused(r) = timeout_refusal(&new, "T-1") else {
        panic!("expected a refusal");
    };
    assert!(r.class.retryable());
    let remedy = r.remedy.expect("remedy");
    assert_eq!(remedy, "frob land T-1");
    assert!(r.next_command.is_some());
    assert!(r.message.contains("re-run") && r.message.contains("timeout_secs"));
}

// frob:ticket 01M4HKDJDC1ZMQRHY83TFM9EYJ
// frob:tests crates/frob-land/src/land.rs::flaky_refusal
#[test]
fn a_flaky_tool_stage_refusal_is_retryable_and_names_the_stage() {
    let new = vec![note("TOOL001", "tool stage `cov` (cargo) exited 1: boom")];
    assert!(tool_failures_only(&new) && !is_timeout_only(&new));
    let LandError::Refused(r) = flaky_refusal(&new, "T-1") else {
        panic!("expected a refusal");
    };
    assert!(r.class.retryable());
    assert!(r.message.contains("cov") && r.message.contains("flaky"));
    assert!(!tool_failures_only(&[note("DUP001", "x")]));
}

// frob:ticket 01M4GRV9YMN2VEPCTMMD5ZJPVH
// frob:tests crates/frob-land/src/land.rs::touches_cone
#[test]
fn a_base_move_forces_a_recheck_only_when_it_touches_the_cone() {
    let ledger = frob_ledger::LedgerConfig::default();
    let change = |path: &str| gob_git::ChangedPath {
        path: path.to_owned(),
        kind: gob_git::ChangeKind::Modified,
    };
    let cone: BTreeSet<String> = ["src/a.rs".to_owned()].into_iter().collect();
    let ledger_path = format!("{}/T-1.toml", ledger.dir);
    let scope = ["lib/**".to_owned()];
    let touches = |paths: &[&str], cone: Option<&BTreeSet<String>>| {
        let changes: Vec<_> = paths.iter().map(|p| change(p)).collect();
        touches_cone(&changes, cone, &scope, &ledger)
    };
    assert!(!touches(&[&ledger_path], Some(&cone)));
    assert!(!touches(&["src/other.rs"], Some(&cone)));
    assert!(touches(&["src/a.rs"], Some(&cone)));
    assert!(
        touches(&["lib/new.rs"], Some(&cone)),
        "added under the scope globs"
    );
    assert!(touches(&["src/other.rs"], None));
    assert!(!touches(&[], None));
}

// frob:ticket 01M4D6NFCDSW5E4FD9X8J3BE8W
// frob:tests crates/frob-land/src/land.rs::detach_worktree
#[test]
fn a_detached_worktree_vanishes_at_once_and_its_leftover_is_swept() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let wt = tmp.path().join("wt");
    std::fs::create_dir_all(wt.join("src")).expect("mkdir");
    let stale = tmp.path().join(format!("old{REMOVING_SUFFIX}"));
    std::fs::create_dir_all(&stale).expect("stale");
    std::fs::write(stale.join(REMOVING_MARKER), "").expect("marker");
    assert!(detach_worktree(&wt));
    assert!(!wt.exists(), "the worktree path is free immediately");
    assert!(
        !stale.exists(),
        "old leftovers are gone before detach returns"
    );
    sweep_removing(tmp.path());
    assert!(!tmp.path().join(format!("wt{REMOVING_SUFFIX}")).exists());
}

// frob:ticket 01M9P4MTHTK4T17H72CDN33QGQ
// frob:tests crates/frob-land/src/land.rs::detach_worktree
#[cfg(windows)]
#[test]
fn on_windows_detaching_leaves_no_removing_directory_behind() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let wt = tmp.path().join("wt");
    std::fs::create_dir_all(wt.join("src")).expect("mkdir");
    assert!(detach_worktree(&wt));
    assert!(!tmp.path().join(format!("wt{REMOVING_SUFFIX}")).exists());
}

// frob:ticket 01M4D6NFCDSW5E4FD9X8J3BE8W
// frob:tests crates/frob-land/src/land.rs::sweep_removing
#[test]
fn the_sweep_spares_a_removing_directory_without_the_marker() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let foreign = tmp.path().join(format!("mine{REMOVING_SUFFIX}"));
    std::fs::create_dir_all(&foreign).expect("foreign");
    std::fs::write(foreign.join("keep.txt"), "x").expect("file");
    let ours = tmp.path().join(format!("ours{REMOVING_SUFFIX}"));
    std::fs::create_dir_all(&ours).expect("ours");
    std::fs::write(ours.join(REMOVING_MARKER), "").expect("marker");
    sweep_removing(tmp.path());
    assert!(
        foreign.join("keep.txt").exists(),
        "the foreign directory survives"
    );
    assert!(!ours.exists(), "the marked directory is deleted");
}

// frob:ticket 01M4HNYRZA7ASMMR6388BJN9BQ
// frob:ticket 01M9GZPNJ2BSX37PBMYKD42ZNN
// frob:tests crates/frob-land/src/land.rs::Publish.advance
#[test]
fn advance_moves_an_unchecked_out_base_by_cas_despite_the_primary_index_lock() {
    let (tmp, dir, repo) = rooted_main_fixture();
    run_git(&repo, &dir, &["branch", "staging"]);
    run_git(&repo, &dir, &["branch", "ticket"]);
    let wt_dir = tmp.path().join("wt");
    run_git(
        &repo,
        &dir,
        &[
            "worktree",
            "add",
            "-q",
            Shown::with_home(&wt_dir, None).as_str(),
            "ticket",
        ],
    );
    run_git(&repo, &wt_dir, &["config", "user.name", "T"]);
    run_git(
        &repo,
        &wt_dir,
        &["commit", "-q", "--allow-empty", "-m", "work"],
    );
    let wt = Repo::discover(&wt_dir).expect("discover");
    let tip = wt.rev_parse("ticket").expect("tip");
    // Another writer holds the primary's index lock for the whole advance.
    let lock = dir.join(".git").join("index.lock");
    std::fs::write(&lock, "").expect("lock");

    let publish = Publish {
        repo: &repo,
        wt: &wt,
        primary: &dir,
        base: "staging",
        branch: "ticket",
        handle: "T",
    };
    let got = publish.advance(false, || Ok(())).expect("advance");
    assert_eq!(got, tip);
    assert_eq!(repo.rev_parse(&base_ref("staging")).expect("base"), tip);
    assert!(lock.exists(), "the index lock was never touched");
}

// frob:ticket 01M7ATYEXWQEBT3NPC65JBQCNJ
// frob:tests crates/frob-land/src/land.rs::code_reached_base
#[test]
fn a_done_ticket_whose_branch_is_not_on_the_base_is_not_settled() {
    let (_tmp, dir, repo) = rooted_main_fixture();
    run_git(&repo, &dir, &["checkout", "-q", "-b", "ticket/x"]);
    run_git(
        &repo,
        &dir,
        &["commit", "-q", "--allow-empty", "-m", "work"],
    );
    run_git(&repo, &dir, &["checkout", "-q", "main"]);
    assert!(!code_reached_base(&repo, "main", "ticket/x"), "failed FF");
    run_git(&repo, &dir, &["merge", "-q", "--ff-only", "ticket/x"]);
    assert!(code_reached_base(&repo, "main", "ticket/x"));
    run_git(&repo, &dir, &["branch", "-q", "-D", "ticket/x"]);
    assert!(code_reached_base(&repo, "main", "ticket/x"), "gone branch");
}

// frob:ticket 01M41RK1G648EJJNRK4G5RJY40
// frob:tests crates/frob-land/src/land.rs::is_inside
#[test]
fn is_inside_is_true_for_the_dir_and_its_descendants_only() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let wt = tmp.path().join("wt");
    let sub = wt.join("src");
    std::fs::create_dir_all(&sub).expect("mkdir");
    let sibling = tmp.path().join("wt-other");
    std::fs::create_dir_all(&sibling).expect("mkdir");
    assert!(is_inside(&wt, &wt));
    assert!(is_inside(&sub, &wt));
    assert!(
        !is_inside(&sibling, &wt),
        "a name prefix is not containment"
    );
    assert!(!is_inside(tmp.path(), &wt));
}

// frob:ticket 01M1QDTYR2FFF5HYHVZP2W1WMP
// frob:tests crates/frob-land/src/land.rs::sharing_tickets
#[test]
fn a_series_worktree_is_kept_until_its_last_holder_lands() {
    let (a, b, c) = (TicketId::mint(), TicketId::mint(), TicketId::mint());
    let series = Path::new("/wt/series");
    let other = Path::new("/wt/other");
    let holders = [(a, series), (b, series), (c, other)];
    assert_eq!(sharing_tickets(holders, a, series), Some(vec![b]));
    assert_eq!(sharing_tickets([(a, series), (c, other)], a, series), None);
    assert_eq!(sharing_tickets([(a, series)], a, series), None);
}

// frob:ticket 01M93G3TA1XNFDY6PFZZKTAFAV
// frob:tests crates/frob-land/src/land.rs::sharing_or_unknown
#[test]
fn a_failed_lease_snapshot_keeps_the_worktree() {
    let held: Result<Vec<(TicketId, PathBuf)>, String> = Err("boom".to_owned());
    let kept = sharing_or_unknown(held, TicketId::mint(), Path::new("/wt/series"));
    assert_eq!(kept, Some(Vec::new()));
}

// frob:ticket 01M93G3TA1XNFDY6PFZZKTAFAV
// frob:tests crates/frob-land/src/land.rs::kept_for_siblings_note
#[test]
fn the_kept_note_says_when_sharing_could_not_be_ruled_out() {
    assert!(kept_for_siblings_note("b", &[]).contains("lease snapshot failed"));
}

// frob:ticket 01M5ED9XX1V96EW1F9J9ZK069N
// frob:tests crates/frob-land/src/land.rs::sole_holder
#[test]
fn land_with_no_handle_refuses_when_several_tickets_share_the_worktree() {
    let (a, b) = (TicketId::mint(), TicketId::mint());
    let here = Path::new("/wt/series");
    assert_eq!(sole_holder(&[a], here).unwrap(), a);
    let code = |r: Result<TicketId, LandError>| match r {
        Err(LandError::Refused(r)) => r.code.clone(),
        other => panic!("expected a refusal, got {other:?}"),
    };
    assert_eq!(code(sole_holder(&[a, b], here)), "E-LAND-AMBIGUOUS");
    assert_eq!(code(sole_holder(&[], here)), "E-LAND-NOT-LEASED");
}

// frob:ticket 01M9WH4FN2CAV30FX4381A0RVM
// frob:tests crates/frob-land/src/land.rs::not_in_progress_message
#[test]
fn a_todo_ticket_with_a_branch_is_told_to_run_work_which_reuses_it() {
    let text = not_in_progress_message("~ABC123", Category::Todo, Some(Path::new("/wt/ABC123")));
    assert!(text.contains("`frob work ~ABC123`"), "{text}");
    assert!(text.contains("ticket/ABC123"), "{text}");
    assert!(text.contains("reuses that existing branch"), "{text}");
}
