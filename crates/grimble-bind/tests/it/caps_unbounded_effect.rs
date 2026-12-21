//! `unbounded-effect/<cause>` (docs/design/grimble/unknown-callee.md sections 2 and 5): each
//! undecidable CAP001 finding names its cause, the renamed stand-in is parked by an accept that
//! names it, and `arbitrary-execution` is never parked by an `accept`.

// frob:ticket 01MA0FFN61Z9JR680WMNXDP62M

use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

const TABLE: &str = "pub trait Table { fn get(&self, k: &str) -> Option<String>; }\npub fn lookup<T: Table>(t: &T) -> Option<String> {\n    t.get(\"version\")\n}\n";
const SHELL: &str = "c=r\n$c\"m\" -rf x\n";
const EVAL: &str = "def go(s):\n    eval(s)\n";

fn bind(path: &str, src: &str, extra: &str) -> Binding {
    bind_files(&[(path, src)], extra)
}

fn bind_files(files: &[(&str, &str)], extra: &str) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("src")).unwrap();
    std::fs::create_dir_all(dir.path().join("design")).unwrap();
    for (path, src) in files {
        std::fs::create_dir_all(dir.path().join(path).parent().unwrap()).unwrap();
        std::fs::write(dir.path().join(path), src).unwrap();
    }
    let model = format!(
        "grimble = \"2\";\nmodule m;\nnode a : trusted {{\n  owns \"src/**\";\n  {extra}\n}}\n"
    );
    std::fs::write(dir.path().join("design/model.grmb"), &model).unwrap();
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
    let mf = ModelFiles::new().with_file("design/model.grmb", model.into_bytes());
    grimble_bind::bind(&BindInput {
        root: dir.path(),
        entries: &walked.files,
        model: &mf,
        modeled: &[],
        strict: false,
        rename_min_tokens: 12,
        ledger_dir: "tickets",
    })
}

/// Messages of the findings of `rule`.
fn messages(b: &Binding, rule: &str) -> Vec<String> {
    b.findings
        .iter()
        .filter(|f| f.rule == rule)
        .map(|f| f.message.clone())
        .collect()
}

fn accept(atom: &str, at: &str, reason: Option<&str>) -> String {
    let reason = reason
        .map(|r| format!(" reason=\"{r}\""))
        .unwrap_or_default();
    format!(
        "accept CAP001 for \"{atom}\" at \"{at}\" owner=lognd until=2999-01-01 because=\"x\"{reason};"
    )
}

// frob:tests crates/grimble-bind/src/caps.rs::pass_hint
#[test]
fn an_untyped_receiver_names_bounded_candidates() {
    let m = messages(&bind("src/lib.rs", TABLE, ""), "CAP001");
    assert!(
        m.iter()
            .any(|m| m.contains("(unbounded-effect/bounded-candidates)")
                && m.contains("reason=\"unresolved-edge\"")),
        "{m:?}"
    );
}

// frob:ticket 01MA0FFPJREKS9053KN2Q3690V
// frob:tests crates/grimble-bind/src/caps/candidates.rs::note
#[test]
fn an_untyped_receiver_names_its_candidate_set_and_the_grant_naming_the_union() {
    let m = messages(&bind("src/lib.rs", TABLE, ""), "CAP001");
    let net = m
        .iter()
        .find(|m| m.starts_with("`net.connect`"))
        .unwrap_or_else(|| panic!("{m:?}"));
    assert!(
        net.contains("candidate sets: src/lib.rs:3 <unresolved receiver>.get is one of"),
        "{net}"
    );
    assert!(net.contains("whose union is {"), "{net}");
    assert!(net.contains("net.connect"), "{net}");
    assert!(
        net.contains("may net.connect at \"src/lib.rs::lookup\""),
        "{net}"
    );
    // the set is a report: the finding is the same undecidable use, with the same reason
    assert!(net.contains("reason=\"unresolved-edge\""), "{net}");
}

// frob:ticket 01MA0FFPJREKS9053KN2Q3690V
// frob:tests crates/grimble-bind/src/caps/candidates.rs::note
#[test]
fn the_grant_the_set_names_covers_the_site() {
    let b = bind(
        "src/lib.rs",
        TABLE,
        "may net.connect at \"src/lib.rs::lookup\" because=\"x\";",
    );
    let m = messages(&b, "CAP001");
    assert!(!m.iter().any(|m| m.starts_with("`net.connect`")), "{m:?}");
}

// frob:ticket 01MA0FFPJREKS9053KN2Q3690V
// frob:tests crates/grimble-bind/src/caps/candidates.rs::note
#[test]
fn a_known_prefix_names_the_callees_under_it() {
    let src = "import subprocess\n\ndef go(n):\n    getattr(subprocess, n)('x')\n";
    let m = messages(&bind("src/a.py", src, ""), "CAP001");
    assert!(
        m.iter().any(
            |m| m.contains("candidate sets: src/a.py:4 subprocess is one of")
                && m.contains("subprocess.run")
                && m.contains("may process.spawn at \"src/a.py::go\"")
        ),
        "{m:?}"
    );
}

// frob:ticket 01MA0FFPJREKS9053KN2Q3690V
// frob:tests crates/grimble-bind/src/caps/candidates.rs::of_callee
#[test]
fn a_prefix_reaching_more_callees_than_the_bound_names_no_set_and_still_fails_closed() {
    let src = "import os\n\ndef go(n):\n    getattr(os, n)('x')\n";
    let m = messages(&bind("src/a.py", src, ""), "CAP001");
    assert!(
        m.iter()
            .any(|m| m.contains("src/a.py:4 os") && m.contains("reason=\"unresolved-edge\"")),
        "{m:?}"
    );
    assert!(!m.iter().any(|m| m.contains("candidate sets")), "{m:?}");
}

// frob:ticket 01MA0FFPJREKS9053KN2Q3690V
// frob:tests crates/grimble-bind/src/caps/candidates.rs::note
#[test]
fn an_opaque_value_names_no_candidate_set() {
    let m = messages(&bind("src/a.sh", SHELL, ""), "CAP001");
    assert!(!m.is_empty(), "the opaque site still fails closed");
    assert!(!m.iter().any(|m| m.contains("candidate sets")), "{m:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::vocab_hits
#[test]
fn a_computed_callee_is_opaque_value_and_an_accept_naming_it_parks_it() {
    let m = messages(&bind("src/a.sh", SHELL, ""), "CAP001");
    assert!(
        m.iter()
            .any(|m| m.contains("`unbounded-effect/opaque-value`")
                && m.contains("(unbounded-effect/opaque-value)")),
        "{m:?}"
    );
    let parked = bind(
        "src/a.sh",
        SHELL,
        &accept(
            "unbounded-effect/opaque-value",
            "src/a.sh",
            Some("unresolved-edge"),
        ),
    );
    assert!(
        messages(&parked, "CAP001").is_empty(),
        "{:?}",
        parked.findings
    );
    assert!(
        messages(&parked, "CAP009").is_empty(),
        "{:?}",
        parked.findings
    );
}

// frob:tests crates/grimble-bind/src/model.rs::silencer
#[test]
fn the_old_spelling_parks_nothing() {
    let b = bind(
        "src/a.sh",
        SHELL,
        &accept("unknown-callee", "src/a.sh", Some("unresolved-edge")),
    );
    assert_eq!(messages(&b, "CAP001").len(), 1, "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/caps.rs::decided_hint
#[test]
fn an_evaluator_is_arbitrary_execution() {
    let m = messages(&bind("src/a.py", EVAL, ""), "CAP001");
    assert!(
        m.iter()
            .any(|m| m.contains("unbounded-effect/arbitrary-execution")
                && m.contains("never parked by an `accept`")),
        "{m:?}"
    );
}

// --- ticket 01MA0FFNWXTWX4HR2Q4D11N3R9: the silent causes C6 and C12 fail closed ---

const FN_PARAM: &str = "pub fn run(f: fn()) {\n    f();\n}\n";
const FN_CLOSURE: &str = "pub fn run() -> u8 {\n    let f = |x: u8| x + 1;\n    f(1)\n}\n";
const PY_CALLBACK: &str = "def run(cb):\n    cb()\n";
const MANIFEST: &str = "[package]\nname = \"a\"\nversion = \"0.1.0\"\n[dependencies]\nleftpad = \"1\"\nureq = \"2\"\nlocal = { path = \"../local\" }\n";
const DEP_CALL: &str = "pub fn run() -> String {\n    leftpad::pad(\"x\")\n}\n";
const DECIDED_DEPS: &str = "pub fn run(a: &mut u8, b: &mut u8) {\n    std::mem::swap(a, b);\n    ureq::is_pure_helper();\n    local::helper();\n}\n";

/// The CAP001 messages naming `atom`.
fn naming(b: &Binding, atom: &str) -> Vec<String> {
    messages(b, "CAP001")
        .into_iter()
        .filter(|m| m.contains(atom))
        .collect()
}

// frob:tests crates/grimble-bind/src/caps/silent.rs::scan_function_values
#[test]
fn a_call_through_a_function_parameter_is_opaque_value() {
    for (path, src) in [("src/lib.rs", FN_PARAM), ("src/a.py", PY_CALLBACK)] {
        let m = naming(&bind(path, src, ""), "unbounded-effect/opaque-value");
        assert!(
            m.iter().any(|m| m.contains("(function value)")
                && m.contains("reason=\"unresolved-edge\"")),
            "{path}: {m:?}"
        );
    }
}

// frob:tests crates/grimble-bind/src/caps/silent.rs::scan_function_values
#[test]
fn a_call_through_a_closure_literal_stays_quiet() {
    let b = bind("src/lib.rs", FN_CLOSURE, "");
    assert!(
        naming(&b, "unbounded-effect/opaque-value").is_empty(),
        "{:?}",
        b.findings
    );
}

const PRIV_PARAM: &str = "fn run(f: fn()) {\n    f();\n}\npub fn go() {\n    run(|| ());\n}\n";

// frob:ticket 01MA45A8MS3CMK5RSMFZ087QGP
// frob:tests crates/grimble-bind/src/caps/silent.rs::scan_function_values
#[test]
fn a_parameter_of_a_private_function_called_with_closures_is_decided() {
    let b = bind("src/lib.rs", PRIV_PARAM, "");
    assert!(
        naming(&b, "unbounded-effect/opaque-value").is_empty(),
        "{:?}",
        b.findings
    );
}

// frob:ticket 01MA45A8MS3CMK5RSMFZ087QGP
// frob:tests crates/grimble-bind/src/caps/silent.rs::scan_function_values
#[test]
fn a_forwarded_pub_value_or_child_module_parameter_stays_opaque_value() {
    let cases: [(&str, Vec<(&str, &str)>); 4] = [
        (
            "a forwarded parameter",
            vec![(
                "src/lib.rs",
                "fn run(f: fn()) {\n    f();\n}\npub fn go(g: fn()) {\n    run(g);\n}\n",
            )],
        ),
        (
            "a pub function",
            vec![(
                "src/lib.rs",
                "pub fn run(f: fn()) {\n    f();\n}\npub fn go() {\n    run(|| ());\n}\n",
            )],
        ),
        (
            "a function used as a value",
            vec![(
                "src/lib.rs",
                "fn run(f: fn()) {\n    f();\n}\npub fn go() -> fn(fn()) {\n    run(|| ());\n    run\n}\n",
            )],
        ),
        (
            "a function a child module names",
            vec![
                ("src/lib.rs", PRIV_PARAM),
                (
                    "src/lib/child.rs",
                    "pub fn other(g: fn()) {\n    super::run(g);\n}\n",
                ),
            ],
        ),
    ];
    for (what, files) in cases {
        let files: Vec<(&str, &str)> = files;
        let b = bind_files(&files, "");
        assert!(
            !naming(&b, "unbounded-effect/opaque-value").is_empty(),
            "{what}: {:?}",
            b.findings
        );
    }
}

// frob:tests crates/grimble-bind/src/caps/silent.rs::scan_function_values
#[test]
fn an_accept_naming_the_function_value_parks_it() {
    let b = bind(
        "src/lib.rs",
        FN_PARAM,
        &accept(
            "unbounded-effect/opaque-value",
            "src/lib.rs",
            Some("unresolved-edge"),
        ),
    );
    assert!(messages(&b, "CAP001").is_empty(), "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/caps/silent.rs::Dependencies.unvouched
#[test]
fn a_call_into_an_unvouched_dependency_fails_closed() {
    let b = bind_files(&[("Cargo.toml", MANIFEST), ("src/lib.rs", DEP_CALL)], "");
    let m = naming(&b, "unbounded-effect/unvouched-dependency");
    assert!(
        m.iter().any(|m| m.contains("leftpad::pad")
            && m.contains("(unbounded-effect/unvouched-dependency)")
            && m.contains("reason=\"unknown-dep\"")),
        "{m:?}"
    );
}

// frob:tests crates/grimble-bind/src/caps/silent.rs::Dependencies.unvouched
#[test]
fn std_a_vetted_dependency_and_a_path_dependency_stay_quiet() {
    let b = bind_files(
        &[("Cargo.toml", MANIFEST), ("src/lib.rs", DECIDED_DEPS)],
        "",
    );
    assert!(
        naming(&b, "unbounded-effect/unvouched-dependency").is_empty(),
        "{:?}",
        b.findings
    );
}

// frob:tests crates/grimble-bind/src/caps/silent.rs::Dependencies.unvouched
#[test]
fn a_pack_vouched_pure_dependency_stays_quiet_and_an_unlisted_one_fires() {
    let manifest = "[package]\nname = \"a\"\nversion = \"0.1.0\"\n[dependencies]\nserde_json = \"1\"\nleftpad = \"1\"\n";
    let pure = "pub fn run() -> String {\n    serde_json::to_string(&1).unwrap()\n}\n";
    let unlisted = "pub fn run() {\n    leftpad::pad(\"x\");\n}\n";
    let b = bind_files(&[("Cargo.toml", manifest), ("src/lib.rs", pure)], "");
    assert!(
        naming(&b, "unbounded-effect/unvouched-dependency").is_empty(),
        "{:?}",
        b.findings
    );
    let b = bind_files(&[("Cargo.toml", manifest), ("src/lib.rs", unlisted)], "");
    assert!(
        !naming(&b, "unbounded-effect/unvouched-dependency").is_empty(),
        "{:?}",
        b.findings
    );
}

// frob:tests crates/grimble-bind/src/caps.rs::undecided_reason
#[test]
fn an_accept_with_unknown_dep_parks_an_unvouched_dependency() {
    let files = [("Cargo.toml", MANIFEST), ("src/lib.rs", DEP_CALL)];
    let parked = bind_files(
        &files,
        &accept(
            "unbounded-effect/unvouched-dependency",
            "src/lib.rs",
            Some("unknown-dep"),
        ),
    );
    assert!(
        messages(&parked, "CAP001").is_empty(),
        "{:?}",
        parked.findings
    );
    let wrong = bind_files(
        &files,
        &accept(
            "unbounded-effect/unvouched-dependency",
            "src/lib.rs",
            Some("unresolved-edge"),
        ),
    );
    assert_eq!(messages(&wrong, "CAP001").len(), 1, "{:?}", wrong.findings);
}

// frob:tests crates/grimble-bind/src/caps.rs::cap009
#[test]
fn no_accept_parks_arbitrary_execution() {
    let bare = bind("src/a.py", EVAL, "");
    let before = messages(&bare, "CAP001").len();
    assert!(before >= 1, "{:?}", bare.findings);
    for (atom, reason) in [
        ("code.eval", None),
        ("code.eval", Some("unresolved-edge")),
        (
            "unbounded-effect/arbitrary-execution",
            Some("unresolved-edge"),
        ),
    ] {
        let b = bind("src/a.py", EVAL, &accept(atom, "src/a.py", reason));
        assert_eq!(
            messages(&b, "CAP001").len(),
            before,
            "{atom}: {:?}",
            b.findings
        );
        let refused = messages(&b, "CAP009");
        assert!(
            refused.iter().any(|m| m.contains("never acceptable")),
            "{atom}: {refused:?}"
        );
    }
}

const RUN_RESTRICTED: &str = "pub(crate) fn run(f: fn()) {\n    f();\n}\n";
const UNPUBLISHED: &str = "[package]\nname = \"a\"\nversion = \"0.1.0\"\npublish = false\n";
const PUBLISHED: &str = "[package]\nname = \"a\"\nversion = \"0.1.0\"\n";

fn opaque(files: &[(&str, &str)]) -> Vec<String> {
    naming(&bind_files(files, ""), "unbounded-effect/opaque-value")
}

// frob:ticket 01MA45A9AK7Y48T6X7KBT9JMYR
// frob:tests crates/grimble-bind/src/caps/arg_flow.rs::ArgFlow.decides
#[test]
fn a_parameter_is_decided_by_callers_in_other_files() {
    let callers = "use crate::util::run;\nfn helper() {}\npub fn go() {\n    run(|| ());\n    run(helper);\n    crate::util::run(&|| ());\n}\n";
    let m = opaque(&[
        ("src/util.rs", RUN_RESTRICTED),
        ("src/lib.rs", "mod util;\nmod user;\n"),
        ("src/user.rs", callers),
    ]);
    assert!(m.is_empty(), "{m:?}");
}

// frob:ticket 01MA45A9AK7Y48T6X7KBT9JMYR
// frob:tests crates/grimble-bind/src/caps/arg_flow.rs::ArgFlow.decides
#[test]
fn a_pub_function_is_decided_only_in_an_unpublished_crate() {
    let pub_run = "pub fn run(f: fn()) {\n    f();\n}\n";
    let callers = "pub fn go() {\n    crate::util::run(|| ());\n}\n";
    let files = |manifest| {
        vec![
            ("Cargo.toml", manifest),
            ("src/util.rs", pub_run),
            ("src/user.rs", callers),
        ]
    };
    let m = opaque(&files(UNPUBLISHED));
    assert!(m.is_empty(), "{m:?}");
    let m = opaque(&files(PUBLISHED));
    assert!(!m.is_empty(), "a published crate may have outside callers");
}

// frob:ticket 01MAD2C92MF34K12STQ9ZB3NXB
// frob:tests crates/grimble-bind/src/caps/arg_flow.rs::unexported_file
#[test]
fn a_pub_function_no_other_crate_can_name_is_decided_by_its_callers() {
    let pub_run = "pub fn run(f: fn()) {\n    f();\n}\n";
    let go = "pub fn go() {\n    run(|| ());\n}\n";
    let open_caller = "pub fn go() -> fn(fn()) {\n    run\n}\n";
    // a test crate and a bin-only crate: no outside callers, in a published crate
    let m = opaque(&[
        ("Cargo.toml", PUBLISHED),
        ("tests/it/util.rs", pub_run),
        ("tests/it/user.rs", go),
    ]);
    assert!(m.is_empty(), "{m:?}");
    let m = opaque(&[
        ("Cargo.toml", PUBLISHED),
        ("src/main.rs", "mod util;\nmod user;\nfn main() {}\n"),
        ("src/util.rs", pub_run),
        ("src/user.rs", go),
    ]);
    assert!(m.is_empty(), "{m:?}");
    // fail closed: a library target, a non-literal caller
    let m = opaque(&[
        ("Cargo.toml", PUBLISHED),
        ("src/lib.rs", "pub mod util;\nmod user;\n"),
        ("src/main.rs", "fn main() {}\n"),
        ("src/util.rs", pub_run),
        ("src/user.rs", go),
    ]);
    assert!(!m.is_empty(), "a library module is reachable");
    let m = opaque(&[
        ("Cargo.toml", PUBLISHED),
        ("tests/it/util.rs", pub_run),
        ("tests/it/user.rs", open_caller),
    ]);
    assert!(!m.is_empty(), "a value reference keeps it opaque");
}

// frob:ticket 01MAD2C92MF34K12STQ9ZB3NXB
// frob:tests crates/grimble-bind/src/caps/arg_flow.rs::ArgFlow.decides
#[test]
fn a_callback_read_by_its_own_shadowing_let_is_decided() {
    let run = "fn run(owner: impl Fn() -> String) {\n    let r = Some(1).map(|_| {\n        let owner = owner();\n        owner\n    });\n}\npub fn go() {\n    run(|| String::new());\n}\n";
    let m = opaque(&[("Cargo.toml", UNPUBLISHED), ("src/lib.rs", run)]);
    assert!(m.is_empty(), "{m:?}");
    let bad = run.replace("run(|| String::new());", "let g = pick();\n    run(g);");
    let m = opaque(&[("Cargo.toml", UNPUBLISHED), ("src/lib.rs", &bad)]);
    assert!(!m.is_empty(), "an opaque caller keeps it opaque");
}

// frob:ticket 01MA45A9AK7Y48T6X7KBT9JMYR
// frob:tests crates/grimble-bind/src/caps/arg_flow.rs::ArgFlow.decides
#[test]
fn an_unproven_caller_in_another_file_leaves_the_parameter_opaque_value() {
    let cases: [(&str, &str); 9] = [
        (
            "a forwarded parameter",
            "pub fn go(g: fn()) {\n    crate::util::run(g);\n}\n",
        ),
        (
            "a value reference",
            "pub fn go() -> fn(fn()) {\n    crate::util::run\n}\n",
        ),
        (
            "a fn-pointer table",
            "pub fn go() {\n    let t: [fn(fn()); 1] = [crate::util::run];\n    t[0](|| ());\n}\n",
        ),
        (
            "a macro-passed call",
            "pub fn go() {\n    assert_eq!(crate::util::run(|| ()), ());\n}\n",
        ),
        (
            "a renamed import",
            "use crate::util::run as go;\npub fn d() {\n    go(|| ());\n}\n",
        ),
        (
            "a struct field holding the callback",
            "pub struct S { cb: fn() }\npub fn go(s: &S) {\n    crate::util::run(s.cb);\n}\n",
        ),
        (
            "a boxed dyn callback",
            "pub fn go(b: Box<dyn Fn()>) {\n    crate::util::run(&*b);\n}\n",
        ),
        (
            "a returned callback",
            "fn make() -> fn() { || () }\npub fn go() {\n    crate::util::run(make());\n}\n",
        ),
        (
            "a trait method of that name",
            "pub trait T { fn run(&self, f: fn()); }\npub struct S;\nimpl T for S { fn run(&self, _f: fn()) {} }\npub fn go(s: &S, g: fn()) {\n    s.run(g);\n    crate::util::run(g);\n}\n",
        ),
    ];
    for (what, caller) in cases {
        let m = opaque(&[
            ("src/util.rs", RUN_RESTRICTED),
            ("src/lib.rs", "mod util;\nmod user;\n"),
            ("src/user.rs", caller),
        ]);
        assert!(!m.is_empty(), "{what}: stays opaque-value");
    }
}

// frob:ticket 01MA45A9AK7Y48T6X7KBT9JMYR
// frob:tests crates/grimble-bind/src/caps/arg_flow.rs::ArgFlow.decides
#[test]
fn a_cfg_split_or_included_definition_leaves_the_parameter_opaque_value() {
    let split = "#[cfg(unix)]\npub(crate) fn run(f: fn()) {\n    f();\n}\n#[cfg(not(unix))]\npub(crate) fn run(f: fn()) {\n    f();\n}\n";
    let m = opaque(&[
        ("src/util.rs", split),
        (
            "src/user.rs",
            "pub fn go() {\n    crate::util::run(|| ());\n}\n",
        ),
    ]);
    assert!(!m.is_empty(), "a cfg-split definition");
    let m = opaque(&[
        ("Cargo.toml", UNPUBLISHED),
        ("src/util.rs", RUN_RESTRICTED),
        (
            "src/user.rs",
            "pub fn go() {\n    crate::util::run(|| ());\n}\ninclude!(\"gen.rs\");\n",
        ),
    ]);
    assert!(!m.is_empty(), "a crate that includes source");
}

// frob:ticket 01MA4NAKR9JWQ057JT1EKQJEHD
// frob:tests crates/grimble-bind/src/caps/arg_flow.rs::ArgFlow.unseen
#[test]
fn an_include_opens_only_its_crate_and_the_crates_depending_on_it() {
    let pub_run = "pub fn run(f: fn()) {\n    f();\n}\n";
    let callers = "pub fn go() {\n    crate::util::run(|| ());\n}\n";
    let manifest = |name: &str, deps: &str| {
        format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\npublish = false\n{deps}")
    };
    let a = manifest("a", "");
    let b = manifest("b", "[dependencies]\na = { path = \"../a\" }\n");
    let c = manifest("c", "");
    let with_include = "macro_rules! m {\n    () => {\n        include!(\"gen.rs\")\n    };\n}\n";
    let tree = |include_in: &'static str| {
        let mut files = vec![
            ("a/Cargo.toml", a.as_str()),
            ("a/src/util.rs", pub_run),
            ("a/src/user.rs", callers),
            ("b/Cargo.toml", b.as_str()),
            ("b/src/lib.rs", "pub fn b() {}\n"),
            ("c/Cargo.toml", c.as_str()),
            ("c/src/lib.rs", "pub fn c() {}\n"),
        ];
        files.push((include_in, with_include));
        files
    };
    let m = opaque(&tree("c/src/gen_user.rs"));
    assert!(m.is_empty(), "an include in an unrelated crate: {m:?}");
    let m = opaque(&tree("a/src/gen_user.rs"));
    assert!(!m.is_empty(), "an include in the crate itself stays open");
    let m = opaque(&tree("b/src/gen_user.rs"));
    assert!(!m.is_empty(), "an include in a dependent crate stays open");
}

const FWD_RUN: &str = "fn run(f: fn()) {\n    f();\n}\n";

// frob:ticket 01MA5A6GTQ8MVW4ZAF24K3ZWR1
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
// frob:tests crates/grimble-bind/src/caps/arg_flow.rs::ArgFlow.decides_via
#[test]
fn a_parameter_forwarded_from_a_decided_parameter_is_decided() {
    // run <- mid(g) <- top(h) <- closures and fn items only
    let util = format!(
        "{FWD_RUN}fn mid(g: fn()) {{\n    run(g);\n}}\nfn top(h: fn()) {{\n    mid(&h);\n}}\nfn helper() {{}}\npub fn go() {{\n    top(|| ());\n    top(helper);\n}}\n"
    );
    let m = opaque(&[("Cargo.toml", UNPUBLISHED), ("src/lib.rs", &util)]);
    assert!(m.is_empty(), "{m:?}");
}

// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
// frob:tests crates/grimble-bind/src/caps/arg_flow.rs::ArgFlow.decides_via
#[test]
fn a_recursive_forwarder_adds_no_value_of_its_own() {
    let rec = format!(
        "{FWD_RUN}fn walk(n: u8, g: fn()) {{\n    if n > 0 {{\n        walk(n - 1, g);\n    }}\n    run(g);\n}}\npub fn go() {{\n    walk(3, || ());\n}}\n"
    );
    let m = opaque(&[("Cargo.toml", UNPUBLISHED), ("src/lib.rs", &rec)]);
    assert!(m.is_empty(), "{m:?}");
}

// frob:ticket 01MA5A6GTQ8MVW4ZAF24K3ZWR1
// frob:tests crates/grimble-bind/src/caps/arg_flow.rs::ArgFlow.decides_via
#[test]
fn a_forwarded_parameter_stays_opaque_value_when_any_hop_is_unproven() {
    let cases: [(&str, String, &str); 4] = [
        (
            "the forwarder is pub in a published crate",
            format!("{FWD_RUN}pub fn mid(g: fn()) {{\n    run(g);\n}}\n"),
            PUBLISHED,
        ),
        (
            "one caller of the forwarder passes an unknown value",
            format!(
                "{FWD_RUN}fn mid(g: fn()) {{\n    run(g);\n}}\npub fn a() {{\n    mid(|| ());\n}}\npub fn b(x: Box<dyn Fn()>) {{\n    mid(&*x);\n}}\n"
            ),
            UNPUBLISHED,
        ),
        (
            "the forwarder is used as a value",
            format!(
                "{FWD_RUN}fn mid(g: fn()) {{\n    run(g);\n}}\npub fn a() {{\n    mid(|| ());\n    let _p = mid;\n}}\n"
            ),
            UNPUBLISHED,
        ),
        (
            "a chain longer than the hop limit",
            format!(
                "{FWD_RUN}fn m1(a: fn()) {{ run(a); }}\nfn m2(a: fn()) {{ m1(a); }}\nfn m3(a: fn()) {{ m2(a); }}\nfn m4(a: fn()) {{ m3(a); }}\nfn m5(a: fn()) {{ m4(a); }}\nfn m6(a: fn()) {{ m5(a); }}\npub fn go() {{\n    m6(|| ());\n}}\n"
            ),
            UNPUBLISHED,
        ),
    ];
    for (what, src, manifest) in cases {
        let m = opaque(&[("Cargo.toml", manifest), ("src/lib.rs", &src)]);
        assert!(!m.is_empty(), "{what}: {m:?}");
    }
}
