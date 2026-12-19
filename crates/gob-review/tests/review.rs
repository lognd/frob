//! The git side of independent approval against real temporary repositories.

// frob:ticket 01MA5JVHJQ807ZJ4Y8KKPKAMBM

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

use gob_review::{authors_of, base_name, read_base, reviewers_at_base, reviewers_in};

fn git(dir: &Path, args: &[&str]) {
    let st = Command::new("git")
        .args(args)
        .current_dir(dir)
        .status()
        .expect("git runs");
    assert!(st.success(), "git {args:?}");
}

fn repo(frob_toml: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    git(d, &["init", "-q", "-b", "main"]);
    git(d, &["config", "user.email", "session@example.com"]);
    git(d, &["config", "user.name", "Session"]);
    std::fs::write(d.join("frob.toml"), frob_toml).unwrap();
    std::fs::write(d.join("a.rs"), "fn a() {}\n").unwrap();
    git(d, &["add", "-A"]);
    git(
        d,
        &[
            "-c",
            "user.name=Builder",
            "-c",
            "user.email=builder@example.com",
            "commit",
            "-q",
            "-m",
            "base\n\nCo-Authored-By: Pair <pair@x.io>",
        ],
    );
    dir
}

fn files(f: &[&str]) -> BTreeSet<String> {
    f.iter().map(|s| (*s).to_owned()).collect()
}

const LISTED: &str = "[evidence]\nreviewer_agents = [\"rev-a\"]\n";

// frob:tests crates/gob-review/src/authors.rs::authors_of
#[test]
fn authors_are_committers_trailers_and_the_session_and_doubt_fails_closed() {
    let dir = repo("");
    let d = dir.path();
    let got = authors_of(d, &files(&["a.rs"])).unwrap();
    for who in [
        "builder",
        "builder@example.com",
        "pair",
        "pair@x.io",
        "session",
    ] {
        assert!(got.contains(who), "{who} in {got:?}");
    }
    std::fs::write(d.join("a.rs"), "fn a() { 1; }\n").unwrap();
    let dirty = authors_of(d, &files(&["a.rs"])).unwrap_err();
    assert_eq!(dirty.code, "E-REVIEW-AUTHOR-UNKNOWN");
    let none = authors_of(d, &files(&["missing.rs"])).unwrap_err();
    assert_eq!(none.code, "E-REVIEW-AUTHOR-UNKNOWN");
    let plain = tempfile::tempdir().unwrap();
    let e = authors_of(plain.path(), &files(&["a.rs"])).unwrap_err();
    assert_eq!(e.code, "E-REVIEW-AUTHOR-UNKNOWN");
}

// frob:tests crates/gob-review/src/policy.rs::reviewers_at_base
#[test]
fn the_list_is_the_base_refs_and_a_branch_cannot_add_to_it() {
    let dir = repo("");
    let d = dir.path();
    assert!(reviewers_at_base(d).names.is_empty());
    git(d, &["switch", "-q", "-c", "feat"]);
    std::fs::write(d.join("frob.toml"), LISTED).unwrap();
    git(d, &["commit", "-q", "-am", "list my own reviewer"]);
    let got = reviewers_at_base(d);
    assert!(got.names.is_empty(), "{got:?}");
    assert_eq!(got.base_ref.as_deref(), Some("main"));
    git(d, &["switch", "-q", "main"]);
    git(d, &["merge", "-q", "feat"]);
    assert_eq!(reviewers_at_base(d).names, ["rev-a"]);
}

// frob:tests crates/gob-review/src/policy.rs::reviewers_at_base
#[test]
fn an_unresolvable_base_lists_nobody_and_a_non_repository_too() {
    let dir = repo(LISTED);
    git(dir.path(), &["branch", "-q", "-m", "trunk"]);
    let got = reviewers_at_base(dir.path());
    assert!(got.names.is_empty() && got.base_ref.is_none(), "{got:?}");
    let plain = tempfile::tempdir().unwrap();
    std::fs::write(plain.path().join("frob.toml"), LISTED).unwrap();
    assert!(reviewers_at_base(plain.path()).names.is_empty());
}

// frob:tests crates/gob-review/src/policy.rs::read_base
#[test]
fn an_explicit_base_must_resolve_and_the_default_branches_check_base_names_the_implicit_one() {
    let dir = repo(LISTED);
    let d = dir.path();
    assert!(read_base(d, "no-such", true).is_err());
    let plain = tempfile::tempdir().unwrap();
    assert!(read_base(plain.path(), "main", true).is_err());
    assert_eq!(read_base(plain.path(), "main", false), Ok(None));
    let at = read_base(d, "main", true).unwrap().unwrap();
    assert_eq!(at.git_ref, "main");
    assert_eq!(reviewers_in(at.text.as_deref().unwrap()), ["rev-a"]);
    // The working tree's own `[check] base` names nothing; the default branch's committed file does.
    std::fs::write(d.join("frob.toml"), "[check]\nbase = \"trunk\"\n").unwrap();
    assert_eq!(base_name(d, None), "main");
    assert_eq!(base_name(d, Some("x")), "x");
    git(d, &["commit", "-qam", "name the base", "--no-verify"]);
    assert_eq!(base_name(d, None), "trunk");
    assert_eq!(base_name(plain.path(), None), "main");
}

// frob:tests crates/gob-review/src/policy.rs::reviewers_in
#[test]
fn a_malformed_list_lists_nobody() {
    assert_eq!(reviewers_in(LISTED), ["rev-a"]);
    assert!(reviewers_in("[evidence]\nreviewer_agents = [\"a\", 1]\n").is_empty());
    assert!(reviewers_in("not toml [").is_empty());
    assert!(reviewers_in("").is_empty());
}

// frob:ticket 01MA5PA7T19XJ3SNFMJD5E4PBF
// frob:tests crates/gob-review/src/policy.rs::reviewers_at_base
#[test]
fn no_crate_but_gob_review_reads_the_reviewer_list_out_of_frob_toml() {
    fn rs_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                rs_files(&p, out);
            } else if p.extension().is_some_and(|x| x == "rs") {
                out.push(p);
            }
        }
    }
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    for c in std::fs::read_dir(&crates).unwrap().flatten() {
        if c.file_name() != "gob-review" && c.path().join("src").is_dir() {
            rs_files(&c.path().join("src"), &mut files);
        }
    }
    assert!(files.len() > 100, "the walk found the workspace");
    let needle = ["\"reviewer", "_agents\""].concat();
    let readers: Vec<_> = files
        .iter()
        .filter(|f| std::fs::read_to_string(f).is_ok_and(|t| t.contains(&needle)))
        .collect();
    assert!(
        readers.is_empty(),
        "read the list through gob_review: {readers:?}"
    );
}
