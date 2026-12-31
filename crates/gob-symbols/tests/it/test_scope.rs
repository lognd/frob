//! Fixture workspaces for the test-scope classifier (docs/design/grimble/test-scope.md 3.2, 3.3, 6.1).
//!
//! Each fixture is an in-memory tree of manifests and sources; the classifier reads nothing else.

// frob:ticket 01MA0G55APP2PBADSJV1707WNY

use std::collections::BTreeMap;

use gob_symbols::{
    CargoPackage, ScopeClass, ScopeInput, ScopeMap, ScopeUndecidedReason, classify_scope,
    packages_from_metadata,
};

use ScopeClass::{Prod, Test};

fn tree(files: &[(&str, &str)]) -> BTreeMap<String, String> {
    files
        .iter()
        .map(|(p, t)| ((*p).to_owned(), (*t).to_owned()))
        .collect()
}

fn run(files: &BTreeMap<String, String>) -> ScopeMap {
    classify_scope(&ScopeInput {
        files,
        metadata: None,
        test_attr_macros: &[],
    })
}

fn class_of_text(
    files: &BTreeMap<String, String>,
    map: &ScopeMap,
    path: &str,
    needle: &str,
) -> ScopeClass {
    let at = files[path].find(needle).expect("needle in fixture");
    map.class_at(path, at)
}

const LIB: &str = "[package]\nname = \"app\"\nversion = \"0.1.0\"\n";

// frob:tests crates/gob-symbols/src/test_scope/mod.rs::classify
#[test]
fn cfg_test_module_inline_and_file_is_test_and_the_rest_of_lib_is_prod() {
    let files = tree(&[
        ("Cargo.toml", LIB),
        (
            "src/lib.rs",
            "pub fn api() {}\n#[cfg(test)]\nmod tests {\n    fn helper() {}\n}\n#[cfg(test)]\nmod more;\n",
        ),
        ("src/more.rs", "fn more_helper() {}\n"),
    ]);
    let map = run(&files);
    assert_eq!(map.file_class("src/lib.rs"), Prod);
    assert_eq!(class_of_text(&files, &map, "src/lib.rs", "fn api"), Prod);
    assert_eq!(class_of_text(&files, &map, "src/lib.rs", "fn helper"), Test);
    assert_eq!(map.file_class("src/more.rs"), Test);
    assert!(map.undecided().is_empty(), "{:?}", map.undecided());
}

// frob:tests crates/gob-symbols/src/test_scope/mod.rs::classify
#[test]
fn integration_tests_examples_and_benches_are_test() {
    let files = tree(&[
        ("Cargo.toml", LIB),
        ("src/lib.rs", "pub fn api() {}\n"),
        ("tests/it.rs", "mod common;\n#[test]\nfn t() {}\n"),
        ("tests/common/mod.rs", "pub fn setup() {}\n"),
        (
            "examples/demo.rs",
            "fn main() { std::process::Command::new(\"x\"); }\n",
        ),
        ("benches/speed.rs", "fn main() {}\n"),
        ("benches/multi/main.rs", "mod part;\nfn main() {}\n"),
        ("benches/multi/part.rs", "pub fn p() {}\n"),
    ]);
    let map = run(&files);
    assert_eq!(map.file_class("src/lib.rs"), Prod);
    for f in [
        "tests/it.rs",
        "tests/common/mod.rs",
        "examples/demo.rs",
        "benches/speed.rs",
        "benches/multi/main.rs",
        "benches/multi/part.rs",
    ] {
        assert_eq!(map.file_class(f), Test, "{f}");
    }
}

// frob:tests crates/gob-symbols/src/test_scope/mod.rs::classify
#[test]
fn a_pub_helper_only_tests_call_is_prod() {
    let files = tree(&[
        ("Cargo.toml", LIB),
        ("src/lib.rs", "pub mod support;\n"),
        (
            "src/support.rs",
            "pub fn make_fixture() { let _ = std::net::TcpListener::bind(\"127.0.0.1:0\"); }\n",
        ),
        (
            "tests/it.rs",
            "#[test]\nfn t() { app::support::make_fixture(); }\n",
        ),
    ]);
    let map = run(&files);
    assert_eq!(map.file_class("src/support.rs"), Prod);
    assert_eq!(
        class_of_text(&files, &map, "src/support.rs", "make_fixture"),
        Prod
    );
    assert_eq!(map.file_class("tests/it.rs"), Test);
}

// frob:tests crates/gob-symbols/src/test_scope/mod.rs::classify
#[test]
fn a_file_reached_by_both_a_test_and_a_product_root_is_prod() {
    let files = tree(&[
        ("Cargo.toml", LIB),
        ("src/lib.rs", "#[path = \"../shared/both.rs\"]\nmod both;\n"),
        (
            "tests/it.rs",
            "#[path = \"../shared/both.rs\"]\nmod both;\n",
        ),
        ("shared/both.rs", "pub fn both() {}\n"),
    ]);
    let map = run(&files);
    assert_eq!(map.file_class("shared/both.rs"), Prod);
    assert_eq!(map.file_class("tests/it.rs"), Test);
}

// frob:tests crates/gob-symbols/src/test_scope/mod.rs::classify
#[test]
fn a_path_trick_pulling_a_tests_file_into_the_library_makes_it_prod() {
    let files = tree(&[
        ("Cargo.toml", LIB),
        (
            "src/lib.rs",
            "#[path = \"../tests/helper.rs\"]\nmod helper;\n",
        ),
        (
            "tests/helper.rs",
            "pub fn spawn() { std::process::Command::new(\"sh\"); }\n",
        ),
        ("tests/it.rs", "mod helper;\n#[test]\nfn t() {}\n"),
    ]);
    let map = run(&files);
    assert_eq!(map.file_class("tests/helper.rs"), Prod);
    assert_eq!(map.file_class("tests/it.rs"), Test);
}

// frob:tests crates/gob-symbols/src/test_scope/mod.rs::classify
#[test]
fn a_test_gate_that_also_admits_a_feature_is_prod() {
    let files = tree(&[
        ("Cargo.toml", LIB),
        (
            "src/lib.rs",
            "#[cfg(any(test, feature = \"x\"))]\npub fn leaky() {}\n#[cfg(any(test, feature = \"x\"))]\nmod leaky_mod;\n#[cfg(all(test, unix))]\nfn gated() {}\n#[cfg(not(not(test)))]\nfn gated_too() {}\n",
        ),
        ("src/leaky_mod.rs", "pub fn m() {}\n"),
    ]);
    let map = run(&files);
    assert_eq!(class_of_text(&files, &map, "src/lib.rs", "fn leaky"), Prod);
    assert_eq!(map.file_class("src/leaky_mod.rs"), Prod);
    assert_eq!(
        class_of_text(&files, &map, "src/lib.rs", "fn gated()"),
        Test
    );
    assert_eq!(
        class_of_text(&files, &map, "src/lib.rs", "fn gated_too"),
        Test
    );
}

// frob:tests crates/gob-symbols/src/test_scope/mod.rs::classify
#[test]
fn crates_take_their_class_from_dependency_edge_kinds() {
    let files = tree(&[
        (
            "Cargo.toml",
            "[workspace]\nmembers = [\"crates/*\"]\n[workspace.dependencies]\nsupport = { path = \"crates/support\" }\n",
        ),
        (
            "crates/app/Cargo.toml",
            "[package]\nname = \"app\"\n[dependencies]\nboth = { path = \"../both\" }\n[dev-dependencies]\nsupport.workspace = true\nboth = { path = \"../both\" }\nmacros = { path = \"../macros\" }\n",
        ),
        ("crates/app/src/main.rs", "fn main() {}\n"),
        (
            "crates/support/Cargo.toml",
            "[package]\nname = \"support\"\npublish = false\n",
        ),
        ("crates/support/src/lib.rs", "pub fn fixture() {}\n"),
        (
            "crates/both/Cargo.toml",
            "[package]\nname = \"both\"\npublish = false\n",
        ),
        ("crates/both/src/lib.rs", "pub fn b() {}\n"),
        (
            "crates/macros/Cargo.toml",
            "[package]\nname = \"macros\"\npublish = false\n[lib]\nproc-macro = true\n",
        ),
        ("crates/macros/src/lib.rs", "pub fn m() {}\n"),
    ]);
    let map = run(&files);
    assert_eq!(map.file_class("crates/app/src/main.rs"), Prod);
    assert_eq!(map.file_class("crates/support/src/lib.rs"), Test);
    assert_eq!(map.file_class("crates/both/src/lib.rs"), Prod);
    assert_eq!(map.file_class("crates/macros/src/lib.rs"), Test);
}

// frob:tests crates/gob-symbols/src/test_scope/mod.rs::classify
#[test]
fn a_test_target_whose_file_the_library_also_declares_is_prod() {
    let files = tree(&[
        (
            "Cargo.toml",
            "[package]\nname = \"app\"\n[[test]]\nname = \"it\"\npath = \"src/it.rs\"\n",
        ),
        ("src/lib.rs", "mod it;\n"),
        ("src/it.rs", "pub fn i() {}\n"),
    ]);
    let map = run(&files);
    assert_eq!(map.file_class("src/it.rs"), Prod);
}

// frob:tests crates/gob-symbols/src/test_scope/mod.rs::classify
#[test]
fn a_computed_include_in_product_code_keeps_every_file_of_the_package_prod() {
    let files = tree(&[
        ("Cargo.toml", LIB),
        (
            "src/lib.rs",
            "include!(concat!(env!(\"OUT_DIR\"), \"/gen.rs\"));\n#[cfg(test)]\nmod t;\n",
        ),
        ("src/t.rs", "fn t() {}\n"),
        ("tests/it.rs", "#[test]\nfn t() {}\n"),
    ]);
    let map = run(&files);
    assert_eq!(map.file_class("src/t.rs"), Prod);
    assert_eq!(map.file_class("tests/it.rs"), Prod);
    assert!(
        map.undecided().iter().any(|u| u.path == "tests/it.rs"
            && u.reason == ScopeUndecidedReason::PackageTainted("src/lib.rs".into())),
        "{:?}",
        map.undecided()
    );
}

// frob:tests crates/gob-symbols/src/test_scope/mod.rs::classify
#[test]
fn a_test_attribute_lookalike_is_prod_unless_pinned() {
    let files = tree(&[
        ("Cargo.toml", LIB),
        (
            "src/lib.rs",
            "#[my_crate::test]\nfn upload() {}\n#[tokio::test]\nasync fn t() {}\n",
        ),
    ]);
    let map = run(&files);
    assert_eq!(class_of_text(&files, &map, "src/lib.rs", "fn upload"), Prod);
    assert_eq!(
        class_of_text(&files, &map, "src/lib.rs", "async fn t"),
        Prod
    );
    let pinned = ["tokio::test".to_owned()];
    let map = classify_scope(&ScopeInput {
        files: &files,
        metadata: None,
        test_attr_macros: &pinned,
    });
    assert_eq!(class_of_text(&files, &map, "src/lib.rs", "fn upload"), Prod);
    assert_eq!(
        class_of_text(&files, &map, "src/lib.rs", "async fn t"),
        Test
    );
    assert!(
        map.undecided()
            .iter()
            .any(|u| u.reason == ScopeUndecidedReason::TestAttrLookalike("my_crate::test".into()))
    );
}

// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
// frob:tests crates/gob-symbols/src/test_scope/mod.rs::classify
#[test]
fn an_unreached_file_stays_prod() {
    let files = tree(&[
        ("Cargo.toml", LIB),
        ("src/lib.rs", "pub fn api() {}\n"),
        ("src/stray.rs", "pub fn s() {}\n"),
    ]);
    let map = run(&files);
    assert_eq!(map.file_class("src/stray.rs"), Prod);
    assert!(
        map.undecided()
            .iter()
            .any(|u| u.path == "src/stray.rs" && u.reason == ScopeUndecidedReason::Unreached)
    );
}

// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
// frob:tests crates/gob-symbols/src/test_scope/mod.rs::classify
#[test]
fn a_macro_declared_module_stays_prod() {
    let files = tree(&[
        ("Cargo.toml", LIB),
        (
            "src/lib.rs",
            "macro_rules! m { () => { #[path = \"../tests/x.rs\"] mod x; } }\nm!();\n",
        ),
        ("tests/x.rs", "pub fn x() {}\n"),
    ]);
    assert_eq!(run(&files).file_class("tests/x.rs"), Prod);
}

// frob:tests crates/gob-symbols/src/test_scope/mod.rs::classify
#[test]
fn a_cfg_attr_path_alternative_selected_only_in_tests_is_test() {
    let files = tree(&[
        ("Cargo.toml", LIB),
        (
            "src/lib.rs",
            "#[cfg_attr(test, path = \"fake_clock.rs\")]\nmod clock;\n",
        ),
        ("src/clock.rs", "pub fn now() {}\n"),
        ("src/fake_clock.rs", "pub fn now() {}\n"),
    ]);
    let map = run(&files);
    assert_eq!(map.file_class("src/clock.rs"), Prod);
    assert_eq!(map.file_class("src/fake_clock.rs"), Test);
}

// frob:tests crates/gob-symbols/src/test_scope/mod.rs::classify
#[test]
fn cargo_metadata_is_the_authority_and_a_disagreement_keeps_the_package_prod() {
    let files = tree(&[
        ("Cargo.toml", LIB),
        ("src/lib.rs", "pub fn api() {}\n"),
        ("tests/it.rs", "#[test]\nfn t() {}\n"),
    ]);
    let json = r#"{"packages":[{"manifest_path":"/r/Cargo.toml","publish":null,
        "targets":[{"kind":["lib"],"src_path":"/r/src/lib.rs"},{"kind":["bin"],"src_path":"/r/tests/it.rs"}],
        "dependencies":[]}]}"#;
    let meta: Vec<CargoPackage> = packages_from_metadata(json, "/r").expect("metadata");
    let map = classify_scope(&ScopeInput {
        files: &files,
        metadata: Some(&meta),
        test_attr_macros: &[],
    });
    assert_eq!(map.file_class("tests/it.rs"), Prod);
    assert!(
        map.undecided()
            .iter()
            .all(|u| u.reason != ScopeUndecidedReason::Unreached)
    );
}

// frob:tests crates/gob-symbols/src/test_scope/mod.rs::classify
#[test]
fn an_unreadable_manifest_makes_every_package_product() {
    let files = tree(&[
        ("Cargo.toml", "[workspace\n"),
        (
            "crates/s/Cargo.toml",
            "[package]\nname = \"s\"\npublish = false\n",
        ),
        ("crates/s/src/lib.rs", "pub fn s() {}\n"),
    ]);
    assert_eq!(run(&files).file_class("crates/s/src/lib.rs"), Prod);
}

// frob:ticket 01MB70B006HKQDTQ9NW9RRJ8WG
// frob:tests crates/gob-symbols/src/test_scope/mod.rs::ScopeMap.files
#[test]
fn files_lists_every_classified_file_with_its_class_and_test_ranges() {
    let files = tree(&[
        ("Cargo.toml", LIB),
        (
            "src/lib.rs",
            "pub fn api() {}\n#[cfg(test)]\nmod tests {\n    fn helper() {}\n}\n",
        ),
        ("tests/it.rs", "#[test]\nfn t() {}\n"),
    ]);
    let map = run(&files);
    let listed = map.files();
    let lib = listed.get("src/lib.rs").expect("lib classified");
    assert_eq!(lib.class, Prod);
    assert_eq!(lib.test_ranges.len(), 1, "{:?}", lib.test_ranges);
    let at = files["src/lib.rs"].find("fn helper").unwrap();
    assert!(lib.test_ranges[0].contains(&at));
    let it = listed
        .get("tests/it.rs")
        .expect("integration test classified");
    assert_eq!(it.class, Test);
    assert!(
        !listed.contains_key("Cargo.toml"),
        "only sources are classified"
    );
}
