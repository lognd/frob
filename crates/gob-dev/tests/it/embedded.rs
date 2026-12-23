//! The packaging guard and the embedded mirrors: what an include may reach, what is mirrored, staleness.

// frob:ticket 01M952AEW2F9WCHMWWMM4VNWEH
// frob:ticket 01M952AJ8D77AQX2TT3MHASA18

use std::path::Path;

use gob_dev::embedded::{EmbeddedError, generate, is_embedded_path, mirror_source};
use gob_dev::package_includes::{
    GuardError, Include, RawInclude, escape_message, inside, is_publishable, raw_includes, resolve,
    rule_page_includes, strip_test_tail, tutorial_topic_includes,
};
use gob_dev::{GenFile, Mode, apply};

/// Lay down `crates/<name>` with a manifest (`publish_line` goes in `[package]`) and `src/lib.rs`.
fn krate(root: &Path, name: &str, publish_line: &str, lib: &str) {
    let dir = root.join("crates").join(name);
    std::fs::create_dir_all(dir.join("src")).expect("mkdir");
    std::fs::write(
        dir.join("Cargo.toml"),
        format!("[package]\nname = \"{name}\"\n{publish_line}\n"),
    )
    .expect("manifest");
    std::fs::write(dir.join("src/lib.rs"), lib).expect("lib");
}

fn write(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
    std::fs::write(path, text).expect("write");
}

// frob:tests crates/gob-dev/src/package_includes.rs::raw_includes
#[test]
fn raw_includes_reads_every_macro_form_and_skips_comments() {
    let text = r#"
// include_str!("../comment.txt")
const A: &str = include_str!("../a.txt");
const B: &[u8] = include_bytes!(
    "../b.bin"
);
const C: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/c.txt"));
const D: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/dir/", $id, ".md"));
const E: &str = my_include_str!("../not.txt");
include!("gen.rs");
"#;
    let got: Vec<(String, bool)> = raw_includes(text)
        .into_iter()
        .map(|i| (i.path, i.from_manifest))
        .collect();
    assert_eq!(
        got,
        vec![
            ("../a.txt".to_owned(), false),
            ("/c.txt".to_owned(), true),
            ("../b.bin".to_owned(), false),
            ("gen.rs".to_owned(), false),
        ]
    );
}

// frob:ticket 01M95S9F90F1Q9JT8SS9SMH9AS
// frob:tests crates/gob-dev/src/package_includes.rs::raw_includes
#[test]
fn raw_includes_reads_path_attributes() {
    let text = r##"
#[path = "../../../packs/x/gen.rs"]
mod gen;
#[path="inner/mod.rs"]
mod inner;
let s = "#[path";
"##;
    let got: Vec<String> = raw_includes(text).into_iter().map(|i| i.path).collect();
    assert_eq!(got, vec!["../../../packs/x/gen.rs", "inner/mod.rs"]);
}

// frob:tests crates/gob-dev/src/package_includes.rs::rule_page_includes
#[test]
fn rule_page_includes_lists_each_id_under_the_crate() {
    let text = "static P: &[Page] = gob_cli::rule_pages![\n    \"AAA001\",\n    \"BBB002\",\n];\n// rule_pages![\"NO\"]\n";
    let got: Vec<String> = rule_page_includes(text)
        .into_iter()
        .map(|i| i.path)
        .collect();
    assert_eq!(
        got,
        vec![
            "embedded/docs/reference/rules/AAA001.md",
            "embedded/docs/reference/rules/BBB002.md"
        ]
    );
}

// frob:tests crates/gob-dev/src/package_includes.rs::strip_test_tail
#[test]
fn strip_test_tail_keeps_code_before_the_test_module_only() {
    let text = "const A: &str = include_str!(\"a\");\n#[cfg(test)]\nmod tests {\n    include_str!(\"b\");\n}\n";
    assert_eq!(
        strip_test_tail(text),
        "const A: &str = include_str!(\"a\");\n"
    );
}

// frob:tests crates/gob-dev/src/package_includes.rs::strip_test_tail
#[test]
fn strip_test_tail_keeps_a_cfg_test_item_that_is_not_the_trailing_module() {
    let helper = "#[cfg(test)]\nfn helper() {}\nconst B: u8 = 1;\n";
    assert_eq!(strip_test_tail(helper), helper);
}

// frob:tests crates/gob-dev/src/package_includes.rs::resolve
#[test]
fn resolve_is_relative_to_the_file_or_the_crate_manifest() {
    let rel = RawInclude {
        path: "../../../packs/x.toml".to_owned(),
        from_manifest: false,
    };
    assert_eq!(
        resolve("crates/c", "crates/c/src/a.rs", &rel),
        "packs/x.toml"
    );
}

// frob:tests crates/gob-dev/src/package_includes.rs::resolve
#[test]
fn resolve_manifest_includes_are_relative_to_the_crate_directory() {
    let manifest = RawInclude {
        path: "/data/y.txt".to_owned(),
        from_manifest: true,
    };
    assert_eq!(
        resolve("crates/c", "crates/c/src/deep/a.rs", &manifest),
        "crates/c/data/y.txt"
    );
}

// frob:tests crates/gob-path/src/lexical.rs::normalize_keeping_parents
#[test]
fn normalize_keeps_leading_parent_steps_it_cannot_cancel() {
    assert_eq!(
        gob_path::normalize_keeping_parents("a", "../../../x"),
        "../../x"
    );
}

// frob:tests crates/gob-dev/src/package_includes.rs::inside
#[test]
fn inside_requires_a_file_below_the_crate_directory() {
    assert!(inside("crates/c", "crates/c/embedded/x"));
    assert!(!inside("crates/c", "crates/cc/x"));
    assert!(!inside("crates/c", "packs/x"));
}

// frob:tests crates/gob-dev/src/package_includes.rs::is_publishable
#[test]
fn publish_false_and_empty_lists_are_not_publishable() {
    let table = |s: &str| s.parse::<toml::Table>().expect("toml");
    assert!(is_publishable(&table("[package]\nname = \"a\"\n")));
    assert!(!is_publishable(&table("[package]\npublish = false\n")));
    assert!(!is_publishable(&table("[package]\npublish = []\n")));
    assert!(is_publishable(&table(
        "[package]\npublish = [\"crates-io\"]\n"
    )));
}

// frob:tests crates/gob-dev/src/embedded.rs::mirror_source
#[test]
fn mirror_source_is_the_path_after_embedded() {
    assert_eq!(
        mirror_source("crates/c", "crates/c/embedded/packs/x.toml"),
        Some("packs/x.toml")
    );
    assert_eq!(mirror_source("crates/c", "crates/c/src/x.toml"), None);
    assert_eq!(mirror_source("crates/c", "packs/x.toml"), None);
    assert!(is_embedded_path("crates/c/embedded/packs/x.toml"));
    assert!(!is_embedded_path("docs/embedded/x.md"));
}

// frob:tests crates/gob-dev/src/package_includes.rs::check
#[test]
fn a_publishable_crate_reaching_outside_fails_naming_the_file() {
    let root = tempfile::tempdir().expect("tmp");
    write(root.path(), "packs/x.toml", "a = 1\n");
    krate(
        root.path(),
        "leaky",
        "",
        "pub const X: &str = include_str!(\"../../../packs/x.toml\");\n",
    );
    let err = generate(root.path(), &[]).expect_err("must fail");
    let text = err.to_string();
    assert!(matches!(err, EmbeddedError::Guard(GuardError::Escapes(_))));
    assert!(text.contains("crates/leaky/src/lib.rs"), "{text}");
    assert!(text.contains("packs/x.toml"), "{text}");
}

// frob:tests crates/gob-dev/src/package_includes.rs::check
#[test]
fn unpublished_crates_and_test_code_may_reach_outside() {
    let root = tempfile::tempdir().expect("tmp");
    write(root.path(), "packs/x.toml", "a = 1\n");
    krate(
        root.path(),
        "private",
        "publish = false",
        "pub const X: &str = include_str!(\"../../../packs/x.toml\");\n",
    );
    krate(
        root.path(),
        "tested",
        "",
        "pub fn f() {}\n#[cfg(test)]\nmod tests {\n    const X: &str = include_str!(\"../../../packs/x.toml\");\n}\n",
    );
    write(
        root.path(),
        "crates/tested/tests/it.rs",
        "const X: &str = include_str!(\"../../../packs/x.toml\");\n",
    );
    assert_eq!(generate(root.path(), &[]).expect("ok"), Vec::new());
}

// frob:tests crates/gob-dev/src/embedded.rs::generate
#[test]
fn a_mirror_include_yields_the_copied_file_and_a_stale_copy_is_reported() {
    let root = tempfile::tempdir().expect("tmp");
    write(root.path(), "packs/x.toml", "a = 1\n");
    krate(
        root.path(),
        "ok",
        "",
        "pub const X: &str = include_str!(\"../embedded/packs/x.toml\");\n",
    );
    let files = generate(root.path(), &[]).expect("generate");
    assert_eq!(
        files,
        vec![GenFile {
            path: "crates/ok/embedded/packs/x.toml".to_owned(),
            content: "a = 1\n".to_owned(),
        }]
    );
    let missing = apply(root.path(), &files, Mode::Check).expect("check");
    assert_eq!(missing.differing, 1, "an absent mirror is stale");
    apply(root.path(), &files, Mode::Write).expect("write");
    let fresh = apply(root.path(), &files, Mode::Check).expect("check");
    assert_eq!((fresh.differing, fresh.marker_problems), (0, 0));
    write(root.path(), "packs/x.toml", "a = 2\n");
    let files = generate(root.path(), &[]).expect("generate");
    let stale = apply(root.path(), &files, Mode::Check).expect("check");
    assert_eq!(
        stale.differing, 1,
        "the source moved on, the mirror did not"
    );
}

// frob:tests crates/gob-dev/src/embedded.rs::generate
#[test]
fn a_generated_source_is_mirrored_from_this_run_not_from_disk() {
    let root = tempfile::tempdir().expect("tmp");
    write(root.path(), "docs/schemas/s.json", "old\n");
    krate(
        root.path(),
        "ok",
        "",
        "pub const X: &str = include_str!(\"../embedded/docs/schemas/s.json\");\n",
    );
    let generated = [GenFile {
        path: "docs/schemas/s.json".to_owned(),
        content: "new\n".to_owned(),
    }];
    let files = generate(root.path(), &generated).expect("generate");
    assert_eq!(files[0].content, "new\n");
}

// frob:tests crates/gob-dev/src/embedded.rs::generate
#[test]
fn a_mirror_of_a_missing_source_fails_naming_it() {
    let root = tempfile::tempdir().expect("tmp");
    krate(
        root.path(),
        "ok",
        "",
        "pub const X: &str = include_str!(\"../embedded/packs/gone.toml\");\n",
    );
    let err = generate(root.path(), &[]).expect_err("must fail");
    assert!(err.to_string().contains("packs/gone.toml"), "{err}");
}

// frob:tests crates/gob-dev/src/files.rs::apply
#[test]
fn a_removed_mirror_file_beside_a_kept_one_is_an_orphan() {
    let root = tempfile::tempdir().expect("tmp");
    write(root.path(), "crates/ok/embedded/packs/x.toml", "a = 1\n");
    write(root.path(), "crates/ok/embedded/packs/old.toml", "b = 1\n");
    let files = [GenFile {
        path: "crates/ok/embedded/packs/x.toml".to_owned(),
        content: "a = 1\n".to_owned(),
    }];
    let r = apply(root.path(), &files, Mode::Check).expect("check");
    assert_eq!(r.marker_problems, 1);
}

// frob:tests crates/gob-dev/src/package_includes.rs::escape_message
#[test]
fn the_escape_message_names_the_file_the_target_and_the_remedy() {
    let include = Include {
        file: "crates/x/src/lib.rs".to_owned(),
        target: "packs/p.toml".to_owned(),
    };
    let text = escape_message(&include);
    assert!(text.starts_with("PKG001: crates/x/src/lib.rs: "), "{text}");
    assert!(text.contains("`packs/p.toml`"), "{text}");
    assert!(text.contains("cargo dev gen embedded"), "{text}");
}

// frob:tests crates/gob-dev/src/package_includes.rs::tutorial_topic_includes
#[test]
fn tutorial_topic_includes_lists_each_topic_under_its_product() {
    let text = "static T: &[TopicFile] = gob_cli::tutorial_topics![\"grimble\", \"menu\", \"first\"];\n// tutorial_topics![\"x\", \"NO\"]\n";
    let got: Vec<String> = tutorial_topic_includes(text)
        .into_iter()
        .map(|i| i.path)
        .collect();
    assert_eq!(
        got,
        vec![
            "embedded/docs/tutorial/grimble/menu.md",
            "embedded/docs/tutorial/grimble/first.md"
        ]
    );
}

// frob:ticket 01MA2BQZZ3Z46N4PPYCMTXPMM9
// frob:tests crates/gob-dev/src/embedded.rs::generate
#[test]
fn a_topic_edit_moves_the_mirror_but_the_manifest_carries_no_digest() {
    let root = tempfile::tempdir().expect("tmp");
    let topic = "---\nid: first\ntitle: First\n---\n\nbody\n";
    write(root.path(), "docs/tutorial/grimble/first.md", topic);
    krate(
        root.path(),
        "ok",
        "",
        "pub static T: &[(&str, &str)] = gob_cli::tutorial_topics![\"grimble\", \"first\"];\n",
    );
    let files = generate(root.path(), &[]).expect("generate");
    let paths: Vec<&str> = files.iter().map(|f| f.path.as_str()).collect();
    assert_eq!(
        paths,
        vec![
            "crates/ok/embedded/docs/tutorial/grimble/first.md",
            "docs/tutorial/MANIFEST.toml"
        ]
    );
    apply(root.path(), &files, Mode::Write).expect("write");
    let fresh = apply(root.path(), &files, Mode::Check).expect("check");
    assert_eq!((fresh.differing, fresh.marker_problems), (0, 0));
    write(
        root.path(),
        "docs/tutorial/grimble/first.md",
        &topic.replace("body", "edited"),
    );
    let files = generate(root.path(), &[]).expect("generate");
    let stale = apply(root.path(), &files, Mode::Check).expect("check");
    assert_eq!(
        stale.differing, 1,
        "only the mirror moves; digests are frob.lock rows"
    );
    let manifest = files
        .iter()
        .find(|f| f.path == "docs/tutorial/MANIFEST.toml")
        .expect("manifest");
    assert!(!manifest.content.contains("sha256"), "{}", manifest.content);
    assert!(
        !manifest.content.contains("digest ="),
        "{}",
        manifest.content
    );
}

// frob:ticket 01MAHBMP1N5CZP04YEMVRXKEBH
// frob:tests crates/gob-dev/src/embedded.rs::seed_missing
#[test]
fn seed_missing_stands_in_for_a_new_rule_page_and_leaves_existing_mirrors() {
    let tmp = tempfile::tempdir().expect("tmp");
    let root = tmp.path();
    krate(
        root,
        "c",
        "",
        "static P: &[Page] = gob_cli::rule_pages![\"NEW001\", \"OLD001\"];\nconst T: &str = include_str!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/embedded/data/x.txt\"));\n",
    );
    write(
        root,
        "crates/c/embedded/docs/reference/rules/OLD001.md",
        "old\n",
    );
    write(root, "data/x.txt", "source text\n");
    write(root, "docs/reference/rules/OLD001.md", "old\n");
    let seeded = gob_dev::embedded::seed_missing(root).expect("seed");
    assert_eq!(seeded.len(), 2, "{seeded:?}");
    let page =
        std::fs::read_to_string(root.join("crates/c/embedded/docs/reference/rules/NEW001.md"))
            .expect("new page seeded");
    assert_eq!(page, gob_dev::embedded::PLACEHOLDER);
    let old =
        std::fs::read_to_string(root.join("crates/c/embedded/docs/reference/rules/OLD001.md"))
            .expect("old page");
    assert_eq!(old, "old\n");
    let copied = std::fs::read_to_string(root.join("crates/c/embedded/data/x.txt")).expect("copy");
    assert_eq!(copied, "source text\n");
    // The generator then replaces the stand-in with the generated page.
    let generated = [GenFile {
        path: "docs/reference/rules/NEW001.md".to_owned(),
        content: "real page\n".to_owned(),
    }];
    let files = generate(root, &generated).expect("generate");
    let mirror = files
        .iter()
        .find(|f| f.path == "crates/c/embedded/docs/reference/rules/NEW001.md")
        .expect("mirror generated");
    assert_eq!(mirror.content, "real page\n");
    assert!(
        gob_dev::embedded::seed_missing(root)
            .expect("again")
            .is_empty()
    );
}
