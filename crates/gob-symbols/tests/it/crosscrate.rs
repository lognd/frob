//! Cross-crate path resolution through `use` imports and the Cargo dependency closure.

// frob:ticket 01M3ZR5KCPY3E3NFCVFS404RDJ

use std::path::Path;

use gob_cache::Cache;
use gob_symbols::{CallEdge, EdgeKind, Status, SymbolGraph, build_graph};
use gob_walk::{WalkConfig, walk};

/// Writes `files` under `root` and builds the graph the way `frob check` does.
fn graph_in(root: &Path, files: &[(&str, &str)]) -> SymbolGraph {
    for (path, text) in files {
        let full = root.join(path);
        std::fs::create_dir_all(full.parent().expect("parent")).expect("mkdir");
        std::fs::write(full, text).expect("write");
    }
    let walked = walk(root, &WalkConfig::default()).expect("walk");
    build_graph(root, &walked.files, &Cache::null())
}

const ROOT: (&str, &str) = ("Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\n");
const A_TOML: (&str, &str) = (
    "crates/a/Cargo.toml",
    "[package]\nname = \"a-lib\"\n\n[dependencies]\n",
);
const B_TOML: (&str, &str) = (
    "crates/b/Cargo.toml",
    "[package]\nname = \"b-app\"\n\n[dependencies]\na-lib = { path = \"../a\" }\n",
);
const C_TOML: (&str, &str) = ("crates/c/Cargo.toml", "[package]\nname = \"c-app\"\n");
const A_LIB: (&str, &str) = (
    "crates/a/src/lib.rs",
    "mod inputs;\npub mod util;\npub use inputs::Inputs;\npub use util::run;\n",
);
const A_INPUTS: (&str, &str) = (
    "crates/a/src/inputs.rs",
    "pub struct Inputs;\nimpl Inputs {\n    pub fn collect() {}\n    pub fn go(&self) {}\n}\n",
);
const A_UTIL: (&str, &str) = ("crates/a/src/util.rs", "pub fn run() {}\n");

/// Every call edge of `g` from a caller ending in `caller`: (callee, status).
fn calls_of(g: &SymbolGraph, caller: &str) -> Vec<(String, Status)> {
    g.edges_with_status()
        .iter()
        .filter(|e| e.kind == EdgeKind::Calls && e.from.to_string().ends_with(caller))
        .filter_map(|e| e.to.as_ref().map(|t| (t.to_string(), e.status)))
        .collect()
}

/// True when `caller` has an unresolved (Unknown) call edge.
fn has_unknown(g: &SymbolGraph, caller: &str) -> bool {
    g.edges_with_status().iter().any(|e| {
        e.kind == EdgeKind::Calls
            && e.status == Status::Unknown
            && e.from.to_string().ends_with(caller)
    })
}

fn tmp() -> tempfile::TempDir {
    tempfile::tempdir().expect("tempdir")
}

// frob:tests crates/gob-symbols/src/graph.rs::SymbolGraph.from_files_with_deps
#[test]
fn use_import_resolves_an_associated_function_in_another_crate() {
    let dir = tmp();
    let t = "use a_lib::Inputs;\n#[test]\nfn t() { Inputs::collect(); }\n";
    let g = graph_in(
        dir.path(),
        &[
            ROOT,
            A_TOML,
            B_TOML,
            A_LIB,
            A_INPUTS,
            A_UTIL,
            ("crates/b/tests/t.rs", t),
        ],
    );
    assert_eq!(
        calls_of(&g, "tests/t.rs::t"),
        [(
            "crates/a/src/inputs.rs::Inputs.collect".to_owned(),
            Status::Must
        )],
        "re-exported through `pub use inputs::Inputs`, one candidate, Must"
    );
    assert!(g.call_edges().iter().any(|e| matches!(
        e,
        CallEdge::Resolved { callee, .. } if callee.to_string().ends_with("Inputs.collect")
    )));
}

// frob:tests crates/gob-symbols/src/graph.rs::SymbolGraph.from_files_with_deps
#[test]
fn module_path_import_and_own_crate_integration_tests_resolve() {
    let dir = tmp();
    let a_lib = (
        "crates/a/src/lib.rs",
        "pub mod inputs;\npub mod util;\npub use util::run;\n",
    );
    let long = "use a_lib::inputs::Inputs;\n#[test]\nfn t() { Inputs::collect(); }\n";
    let g = graph_in(
        dir.path(),
        &[
            ROOT,
            A_TOML,
            B_TOML,
            a_lib,
            A_INPUTS,
            A_UTIL,
            ("crates/b/tests/t.rs", long),
        ],
    );
    assert_eq!(
        calls_of(&g, "tests/t.rs::t"),
        [(
            "crates/a/src/inputs.rs::Inputs.collect".to_owned(),
            Status::Must
        )]
    );
}

// frob:tests crates/gob-symbols/src/graph.rs::SymbolGraph.from_files_with_deps
#[test]
fn module_path_import_and_own_crate_integration_tests_resolve_part_2() {
    let own = "use a_lib::Inputs;\n#[test]\nfn own() { Inputs::collect(); }\n";
    let own_lib = (
        "crates/a/src/lib.rs",
        "pub mod inputs;\npub use inputs::Inputs;\n",
    );
    let dir2 = tmp();
    let g2 = graph_in(
        dir2.path(),
        &[
            ROOT,
            A_TOML,
            own_lib,
            A_INPUTS,
            ("crates/a/tests/own.rs", own),
        ],
    );
    assert_eq!(
        calls_of(&g2, "tests/own.rs::own"),
        [(
            "crates/a/src/inputs.rs::Inputs.collect".to_owned(),
            Status::Must
        )],
        "an integration test names its own crate by package name"
    );
}

// frob:tests crates/gob-symbols/src/graph.rs::SymbolGraph.from_files_with_deps
#[test]
fn imported_functions_and_typed_receivers_resolve_across_crates() {
    let dir = tmp();
    let t = "use a_lib::{Inputs, run};\n\
             #[test]\nfn t() { run(); }\n\
             fn user(i: &Inputs) { i.go(); }\n";
    let g = graph_in(
        dir.path(),
        &[
            ROOT,
            A_TOML,
            B_TOML,
            A_LIB,
            A_INPUTS,
            A_UTIL,
            ("crates/b/tests/t.rs", t),
        ],
    );
    assert_eq!(
        calls_of(&g, "tests/t.rs::t"),
        [("crates/a/src/util.rs::run".to_owned(), Status::Must)]
    );
    assert_eq!(
        calls_of(&g, "tests/t.rs::user"),
        [("crates/a/src/inputs.rs::Inputs.go".to_owned(), Status::Must)]
    );
}

// frob:tests crates/gob-symbols/src/graph.rs::SymbolGraph.from_files_with_deps
#[test]
fn glob_import_resolves_only_when_it_is_the_files_sole_glob() {
    let dir = tmp();
    let sole = "use a_lib::*;\n#[test]\nfn t() { Inputs::collect(); }\n";
    let g = graph_in(
        dir.path(),
        &[
            ROOT,
            A_TOML,
            B_TOML,
            A_LIB,
            A_INPUTS,
            A_UTIL,
            ("crates/b/tests/t.rs", sole),
        ],
    );
    assert_eq!(
        calls_of(&g, "tests/t.rs::t"),
        [(
            "crates/a/src/inputs.rs::Inputs.collect".to_owned(),
            Status::Must
        )]
    );
}

// frob:tests crates/gob-symbols/src/graph.rs::SymbolGraph.from_files_with_deps
#[test]
fn glob_import_resolves_only_when_it_is_the_files_sole_glob_part_2() {
    // A second glob could shadow or also define `Inputs`: stays May.
    let dir2 = tmp();
    let two = "use a_lib::*;\nuse other::*;\n#[test]\nfn t() { Inputs::collect(); }\n";
    let g2 = graph_in(
        dir2.path(),
        &[
            ROOT,
            A_TOML,
            B_TOML,
            A_LIB,
            A_INPUTS,
            A_UTIL,
            ("crates/b/tests/t.rs", two),
        ],
    );
    assert_eq!(
        calls_of(&g2, "tests/t.rs::t"),
        [(
            "crates/a/src/inputs.rs::Inputs.collect".to_owned(),
            Status::May
        )],
        "an ambiguous glob never becomes Must"
    );
}

// frob:tests crates/gob-symbols/src/graph.rs::SymbolGraph.from_files_with_deps
#[test]
fn ambiguous_or_unlinked_cross_crate_calls_never_resolve() {
    let dir = tmp();
    // Two `collect` functions behind one name: an inherent one and a trait impl.
    let inputs = "pub struct Inputs;\n\
                  impl Inputs { pub fn collect() {} }\n\
                  pub trait Collect { fn collect(); }\n\
                  impl Collect for Inputs { fn collect() {} }\n";
    let t = "use a_lib::Inputs;\n#[test]\nfn t() { Inputs::collect(); }\n";
    let g = graph_in(
        dir.path(),
        &[
            ROOT,
            A_TOML,
            B_TOML,
            A_LIB,
            ("crates/a/src/inputs.rs", inputs),
            A_UTIL,
            ("crates/b/tests/t.rs", t),
        ],
    );
    let calls = calls_of(&g, "tests/t.rs::t");
    assert_eq!(calls.len(), 2, "{calls:?}");
    assert!(calls.iter().all(|(_, s)| *s == Status::May), "{calls:?}");
    assert!(
        !g.call_edges()
            .iter()
            .any(|e| matches!(e, CallEdge::Resolved { caller, .. } if caller.to_string().ends_with("tests/t.rs::t"))),
        "two candidates are never a Resolved edge"
    );
    // A crate that does not depend on a-lib cannot call into it.
    let dir2 = tmp();
    let g2 = graph_in(
        dir2.path(),
        &[
            ROOT,
            A_TOML,
            C_TOML,
            A_LIB,
            A_INPUTS,
            A_UTIL,
            ("crates/c/tests/t.rs", t),
        ],
    );
    assert!(calls_of(&g2, "tests/t.rs::t").is_empty());
    assert!(has_unknown(&g2, "tests/t.rs::t"));
}

// frob:ticket 01M3ZVQA77ZEK9DXEN5Z0XMZEG
// frob:tests crates/gob-symbols/src/graph.rs::SymbolGraph.from_files_with_deps
#[test]
fn unknown_receiver_call_poisons_same_named_methods_in_dependency_crates() {
    let dir = tmp();
    // c-app -> b-app -> a-lib; each defines `m(&self)` (and `d` is a different arity).
    let c_toml = (
        "crates/c/Cargo.toml",
        "[package]\nname = \"c-app\"\n\n[dependencies]\nb-app = { path = \"../b\" }\n",
    );
    let a = (
        "crates/a/src/lib.rs",
        "pub struct A;\nimpl A {\n    pub fn m(&self) {}\n    pub fn two(&self, _x: u8) {}\n}\n",
    );
    let b = (
        "crates/b/src/lib.rs",
        "pub struct B;\nimpl B {\n    pub fn m(&self) {}\n}\n",
    );
    let c = (
        "crates/c/src/lib.rs",
        "pub struct C;\nimpl C {\n    pub fn m(&self) {}\n}\npub fn go() { make().m(); }\n",
    );
    let g = graph_in(dir.path(), &[ROOT, A_TOML, B_TOML, c_toml, a, b, c]);
    let mut calls = calls_of(&g, "crates/c/src/lib.rs::go");
    calls.sort();
    let want = [
        "a/src/lib.rs::A.m",
        "b/src/lib.rs::B.m",
        "c/src/lib.rs::C.m",
    ];
    assert_eq!(calls.len(), 3, "{calls:?}");
    for (w, (got, status)) in want.iter().zip(&calls) {
        assert!(got.ends_with(w), "{got} vs {w}");
        assert_eq!(*status, Status::May, "{got}");
    }
    assert!(
        !g.call_edges()
            .iter()
            .any(|e| matches!(e, CallEdge::Resolved { .. })),
        "an unknown receiver never yields a Resolved edge"
    );
    // A crate that links nothing is not given the other crates' methods.
    let g2 = graph_in(
        dir.path(),
        &[(
            "crates/a/src/lib.rs",
            "pub fn lone() { make().m(); }\npub struct A;\nimpl A { pub fn m(&self) {} }\n",
        )],
    );
    let own = calls_of(&g2, "crates/a/src/lib.rs::lone");
    assert_eq!(own.len(), 1, "{own:?}");
}

// frob:ticket 01M3ZWN5CJ3BQVBGBRG62ZYZ2M
// frob:tests crates/gob-symbols/src/graph.rs::SymbolGraph.from_files_with_deps
#[test]
fn unknown_receiver_call_in_file_outside_any_package_reaches_every_crates_methods() {
    let dir = tmp();
    let a = (
        "crates/a/src/lib.rs",
        "pub struct A;\nimpl A {\n    pub fn m(&self) {}\n}\n",
    );
    let b = (
        "crates/b/src/lib.rs",
        "pub struct B;\nimpl B {\n    pub fn m(&self) {}\n}\n",
    );
    let loose = ("scripts/loose.rs", "pub fn go() { make().m(); }\n");
    let g = graph_in(dir.path(), &[A_TOML, B_TOML, a, b, loose]);
    let calls = calls_of(&g, "scripts/loose.rs::go");
    assert_eq!(calls.len(), 2, "{calls:?}");
    assert!(calls.iter().any(|(t, _)| t.ends_with("a/src/lib.rs::A.m")));
    assert!(calls.iter().any(|(t, _)| t.ends_with("b/src/lib.rs::B.m")));
    assert!(calls.iter().all(|(_, s)| *s == Status::May), "{calls:?}");
}

// frob:ticket 01M98BEV7QARMMTN7GAFBV51ZG
// frob:tests crates/gob-symbols/src/graph.rs::Index.linked_crates
#[test]
fn a_dev_dependency_is_not_a_name_only_candidate_of_src_code() {
    let dir = tmp();
    let c_toml = (
        "crates/c/Cargo.toml",
        "[package]\nname = \"c-app\"\n\n[dev-dependencies]\na-lib = { path = \"../a\" }\n",
    );
    let a = (
        "crates/a/src/lib.rs",
        "pub struct A;\nimpl A {\n    pub fn m(&self) {}\n}\n",
    );
    let c = (
        "crates/c/src/lib.rs",
        "pub struct C;\nimpl C {\n    pub fn m(&self) {}\n}\npub fn go() { make().m(); }\n",
    );
    let t = ("crates/c/tests/t.rs", "pub fn t() { make().m(); }\n");
    let g = graph_in(dir.path(), &[ROOT, A_TOML, c_toml, a, c, t]);
    let src = calls_of(&g, "crates/c/src/lib.rs::go");
    assert_eq!(
        src.len(),
        1,
        "src code cannot call a dev-dependency: {src:?}"
    );
    assert!(src[0].0.ends_with("c/src/lib.rs::C.m"), "{src:?}");
    let test = calls_of(&g, "crates/c/tests/t.rs::t");
    assert!(
        test.iter().any(|(t, _)| t.ends_with("a/src/lib.rs::A.m")),
        "a test may call a dev-dependency: {test:?}"
    );
}

// frob:ticket 01M98BEV7QARMMTN7GAFBV51ZG
// frob:tests crates/gob-symbols/src/graph.rs::SymbolGraph.from_files_with_deps
#[test]
fn a_path_call_rooted_at_a_reexported_clap_never_reaches_a_repository_command() {
    let dir = tmp();
    // b-app links a-lib, whose own `Command::new` is unrelated to `a_lib::clap::Command::new`.
    let a = (
        "crates/a/src/lib.rs",
        "pub struct Command;\nimpl Command {\n    pub fn new(_n: &str) -> Self { Self }\n}\n",
    );
    let b = (
        "crates/b/src/lib.rs",
        "pub fn go() { let _ = a_lib::clap::Command::new(\"x\"); }\n",
    );
    let g = graph_in(dir.path(), &[ROOT, A_TOML, B_TOML, a, b]);
    let calls = calls_of(&g, "crates/b/src/lib.rs::go");
    assert!(calls.is_empty(), "{calls:?}");
}

// frob:ticket 01M98SHVPETED4SR706X9SGBAV
// frob:tests crates/gob-symbols/src/graph.rs::Index.is_alias
#[test]
fn an_unrelated_crates_alias_of_the_same_name_does_not_hide_an_imported_type() {
    let dir = tmp();
    let a = "pub struct Runner;\nimpl Runner {\n    pub fn new() -> Runner { Runner }\n    pub fn run(&self) {}\n}\npub struct Other;\nimpl Other {\n    pub fn run(&self) {}\n}\n";
    let b = "use a_lib::Runner;\npub fn f() {\n    let r = Runner::new();\n    r.run();\n}\n";
    let c = "pub type Runner = u8;\n";
    let g = graph_in(
        dir.path(),
        &[
            ROOT,
            A_TOML,
            B_TOML,
            C_TOML,
            ("crates/a/src/lib.rs", a),
            ("crates/b/src/lib.rs", b),
            ("crates/c/src/lib.rs", c),
        ],
    );
    let runs: Vec<_> = calls_of(&g, "::f")
        .into_iter()
        .filter(|(t, _)| t.ends_with("run"))
        .collect();
    assert_eq!(runs.len(), 1, "{runs:?}");
    assert!(runs[0].0.contains("Runner"), "{runs:?}");
    assert_eq!(runs[0].1, Status::Must, "{runs:?}");
}

// frob:ticket 01MA3XCEY692ZD9GCT9QWTAZKM
// frob:tests crates/gob-symbols/src/graph.rs::SymbolGraph.from_files_with_deps
#[test]
fn another_crates_test_helpers_are_never_call_candidates() {
    let dir = tmp();
    // a-lib's integration test defines `helper`; b-app (which depends on a-lib) calls a `helper`
    // it cannot see. No crate links a `tests/` binary, so the call must not reach it.
    let g = graph_in(
        dir.path(),
        &[
            ROOT,
            A_TOML,
            B_TOML,
            A_LIB,
            A_INPUTS,
            A_UTIL,
            ("crates/a/tests/t.rs", "pub fn helper() {}\n"),
            ("crates/b/src/lib.rs", "pub fn go() { helper(); }\n"),
        ],
    );
    let calls = calls_of(&g, "crates/b/src/lib.rs::go");
    assert!(
        calls.iter().all(|(to, _)| !to.contains("/tests/")),
        "{calls:?}"
    );
}

// frob:ticket 01MA4EWRTV2GTTP7PZETJVKM2E
// frob:tests crates/gob-symbols/src/graph.rs::SymbolGraph.from_files_with_deps
#[test]
fn a_crates_own_test_file_still_reaches_its_helper() {
    let dir2 = tmp();
    let g2 = graph_in(
        dir2.path(),
        &[
            ROOT,
            A_TOML,
            A_LIB,
            A_INPUTS,
            A_UTIL,
            (
                "crates/a/tests/t.rs",
                "fn helper() {}\n#[test]\nfn t() { helper(); }\n",
            ),
        ],
    );
    let own = calls_of(&g2, "tests/t.rs::t");
    assert!(
        own.iter().any(|(to, _)| to.ends_with("tests/t.rs::helper")),
        "{own:?}"
    );
}

// frob:ticket 01MA4T7T57BW9Z2EF2W737YJBP
// frob:tests crates/gob-symbols/src/graph.rs::SymbolGraph.from_files_with_deps
#[test]
fn a_tests_helper_name_never_reaches_another_crates_tests_helper() {
    let dir = tmp();
    let g = graph_in(
        dir.path(),
        &[
            ROOT,
            (
                "crates/a/Cargo.toml",
                "[package]\nname = \"a-lib\"\n\n[dev-dependencies]\nb-dev = { path = \"../b\" }\n",
            ),
            ("crates/b/Cargo.toml", "[package]\nname = \"b-dev\"\n"),
            ("crates/b/src/lib.rs", "pub fn x() {}\n"),
            ("crates/b/tests/it/config.rs", "fn write() {}\n"),
            ("crates/a/src/lib.rs", "pub fn y() {}\n"),
            ("crates/a/tests/it/main.rs", "mod common;\nmod ingest;\n"),
            (
                "crates/a/tests/it/common/mod.rs",
                "pub fn write(p: &str) { std::fs::write(p, \"\").unwrap(); }\n",
            ),
            (
                "crates/a/tests/it/ingest.rs",
                "use crate::common;\nuse common::{write};\n#[test]\nfn t() { write(\"x\"); }\n",
            ),
        ],
    );
    let calls = calls_of(&g, "ingest.rs::t");
    assert_eq!(
        calls,
        [(
            "crates/a/tests/it/common/mod.rs::write".to_owned(),
            Status::Must
        )],
        "the helper of the caller's own test binary, and no other crate's"
    );
}

// frob:tests crates/gob-symbols/src/graph.rs::name_scope
// frob:ticket 01MA4T7T57BW9Z2EF2W737YJBP
#[test]
fn a_tests_directory_under_src_stays_in_the_crate_name_scope() {
    let dir = tmp();
    let g = graph_in(
        dir.path(),
        &[
            ("src/widget.rs", "pub fn frobnicate() {}\n"),
            ("src/tests/it.rs", "fn go() { frobnicate(); }\n"),
            (
                "tests/other.rs",
                "fn frobnicate() {}\nfn go2() { frobnicate(); }\n",
            ),
        ],
    );
    assert_eq!(
        calls_of(&g, "src/tests/it.rs::go"),
        [("src/widget.rs::frobnicate".to_owned(), Status::Must)],
        "a tests dir below src/ shares the crate's scope"
    );
    assert_eq!(
        calls_of(&g, "tests/other.rs::go2"),
        [("tests/other.rs::frobnicate".to_owned(), Status::Must)],
        "a top-level integration test keeps its own scope"
    );
}

// frob:tests crates/gob-symbols/src/graph.rs::SymbolGraph.link_extern_imports
// frob:ticket 01MACYTRXHFWNC1X812Y43KZFB
#[test]
fn a_use_of_a_dependency_function_taken_as_a_value_is_a_must_import() {
    let dir = tmp();
    let g = graph_in(
        dir.path(),
        &[
            ROOT,
            (
                "crates/crunk/Cargo.toml",
                "[package]\nname = \"crunk\"\n\n[lib]\nname = \"crunk\"\npath = \"src/lib.rs\"\n\n[[bin]]\nname = \"crunk\"\npath = \"src/main.rs\"\n",
            ),
            ("crates/crunk/src/lib.rs", "pub fn cli() -> u8 { 1 }\n"),
            ("crates/crunk/src/main.rs", "fn main() { crunk::cli(); }\n"),
            (
                "crates/dev/Cargo.toml",
                "[package]\nname = \"gob-dev\"\n\n[dependencies]\ncrunk = { path = \"../crunk\" }\n",
            ),
            ("crates/dev/src/lib.rs", "pub mod products;\n"),
            (
                "crates/dev/src/products.rs",
                "use crunk::cli as crunk_cli;\npub const ROOTS: &[fn() -> u8] = &[crunk_cli];\n",
            ),
        ],
    );
    let imports: Vec<(String, String, Status)> = g
        .edges_with_status()
        .iter()
        .filter(|e| e.kind == EdgeKind::Imports)
        .filter_map(|e| Some((e.from.to_string(), e.to.as_ref()?.to_string(), e.status)))
        .collect();
    assert!(
        imports.contains(&(
            "crates/dev/src/products.rs".to_owned(),
            "crates/crunk/src/lib.rs::cli".to_owned(),
            Status::Must
        )),
        "{imports:?}"
    );
}

// frob:ticket 01MAD95A3DMZ051F86JQVE362S
// frob:tests crates/gob-symbols/src/graph.rs::SymbolGraph.from_files_with_deps
#[test]
fn a_method_of_another_crate_without_pub_is_not_a_name_only_candidate() {
    let dir = tmp();
    let a = (
        "crates/a/src/lib.rs",
        "pub struct A;\nimpl A {\n    fn hidden(&self) {}\n    pub(crate) fn scoped(&self) {}\n    pub fn open(&self) {}\n}\n\
         pub trait T { fn viaTrait(&self); }\nimpl T for A { fn viaTrait(&self) {} }\n",
    );
    let b = (
        "crates/b/src/lib.rs",
        "pub fn go() { make().hidden(); make().scoped(); make().open(); make().viaTrait(); }\n",
    );
    let g = graph_in(dir.path(), &[ROOT, A_TOML, B_TOML, a, b]);
    let calls = calls_of(&g, "crates/b/src/lib.rs::go");
    // A private or crate-visible method cannot be named from another crate.
    assert!(
        !calls.iter().any(|(t, _)| t.ends_with("A.hidden")),
        "{calls:?}"
    );
    assert!(
        !calls.iter().any(|(t, _)| t.ends_with("A.scoped")),
        "{calls:?}"
    );
    // A public method and trait methods stay May candidates.
    assert!(
        calls
            .iter()
            .any(|(t, s)| t.ends_with("A.open") && *s == Status::May),
        "{calls:?}"
    );
    assert!(
        calls.iter().any(|(t, _)| t.ends_with("viaTrait")),
        "{calls:?}"
    );
    // The caller's own crate still sees its private methods.
    let own = (
        "crates/b/src/lib.rs",
        "pub struct B;\nimpl B { fn hidden(&self) {} }\npub fn go() { make().hidden(); }\n",
    );
    let g2 = graph_in(dir.path(), &[own]);
    let calls = calls_of(&g2, "crates/b/src/lib.rs::go");
    assert!(
        calls.iter().any(|(t, _)| t.ends_with("B.hidden")),
        "{calls:?}"
    );
}
