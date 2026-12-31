//! The repository's `.grmb` models as `grimble check` reads them, and the accept baseline counted from them.

// frob:ticket 01MB70B006HKQDTQ9NW9RRJ8WG

use std::path::Path;

fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

// frob:tests crates/grimble-check/src/lib.rs::read_repo_models
#[test]
fn read_repo_models_returns_every_grmb_file_and_nothing_else() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "grimble.toml", "[check]\n");
    write(root, "models/a.grmb", "module a\n");
    write(root, "models/deep/b.grmb", "module b\n");
    write(root, "src/lib.rs", "pub fn f() {}\n");
    let models = grimble_check::read_repo_models(root).unwrap();
    let names: Vec<&str> = models.files.keys().map(String::as_str).collect();
    assert_eq!(names, ["models/a.grmb", "models/deep/b.grmb"]);
    assert_eq!(models.files["models/a.grmb"], b"module a\n");
}

// frob:tests crates/grimble-check/src/lib.rs::read_repo_models
#[test]
fn read_repo_models_rejects_a_malformed_grimble_toml() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "grimble.toml", "[check\n");
    assert!(grimble_check::read_repo_models(dir.path()).is_err());
}

// frob:tests crates/grimble-check/src/lib.rs::accept_count
#[test]
fn accept_count_sums_the_accept_clauses_of_every_model_but_not_words_in_strings_or_comments() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "grimble.toml", "[check]\n");
    assert_eq!(grimble_check::accept_count(root), 0, "no model, no accepts");
    write(
        root,
        "models/a.grmb",
        "// accept in a comment\nnode a { accept x; accept y; }\nlet s = \"accept\";\n",
    );
    write(root, "models/b.grmb", "node b { accept z; }\n");
    write(root, "src/lib.rs", "// accept\n");
    assert_eq!(grimble_check::accept_count(root), 3);
    write(root, "grimble.toml", "[check\n");
    assert_eq!(
        grimble_check::accept_count(root),
        0,
        "a bad table counts as zero"
    );
}
