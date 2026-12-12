//! A CRLF worktree under `core.autocrlf` folds to the same symbol spans as its LF twin, because the
//! symbol view is cached under a key every writer shares and the text is read as git stores it.

// frob:ticket 01M7YD43REEWDDYFCC3XDC1K0J

use std::path::Path;
use std::process::Command;

use grimble_bind::code::Code;

fn git(root: &Path, args: &[&str]) {
    let out = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .expect("run git");
    assert!(out.status.success(), "git {args:?}: {out:?}");
}

const LINES: [&str; 6] = [
    "// padding",
    "// padding",
    "// padding",
    "pub fn first() {}",
    "",
    "pub fn second() {}",
];

fn repo(eol: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path();
    git(root, &["init", "-q"]);
    git(root, &["config", "user.name", "Test User"]);
    git(root, &["config", "user.email", "test@example.com"]);
    git(root, &["config", "core.autocrlf", "true"]);
    // frob:accept LOG001 because="test fixture writes a temp source file, not log output"
    std::fs::write(root.join("lib.rs"), LINES.join(eol) + eol).expect("write");
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "init"]);
    dir
}

fn spans(root: &Path) -> Vec<String> {
    let walked = gob_walk::walk(root, &gob_walk::WalkConfig::default()).expect("walk");
    let code = Code::build(root, &walked.files);
    let file = code.file("lib.rs").expect("lib.rs folded");
    file.symbols()
        .expect("symbols")
        .symbols
        .iter()
        .map(|s| format!("{:?} {:?}", s.symref, s.span))
        .collect()
}

// frob:ticket 01M9N1MJV3AXH5GPJH3CJTK6W9
// frob:tests crates/grimble-bind/src/code.rs::CodeFile.source
#[test]
fn a_re_read_source_through_the_shared_content_source_is_lf_normalized() {
    gob_git::install_content_backend();
    let dir = repo("\r\n");
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).expect("walk");
    let code = Code::build(dir.path(), &walked.files);
    let text = code.file("lib.rs").expect("lib.rs folded").source();
    assert_eq!(text.as_deref(), Some((LINES.join("\n") + "\n").as_str()));
}

// frob:tests crates/grimble-bind/src/code.rs::fold_entry
#[test]
fn a_crlf_worktree_folds_to_the_symbol_spans_of_its_lf_twin() {
    gob_git::install_content_backend();
    let lf = spans(repo("\n").path());
    assert!(!lf.is_empty(), "the fixture must define symbols");
    assert_eq!(lf, spans(repo("\r\n").path()));
}
