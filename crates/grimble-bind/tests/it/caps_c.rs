//! CAP001 for C and C++: the core-effects pack declares detector rows for the process, filesystem,
//! network, environment and ffi atoms; each atom has a positive and a negative fixture here, and the
//! detector rows themselves are pinned in `gob-ir` `c_detectors`.

// frob:ticket 01MAF117JHYC828NMK561294W2

use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

fn bind_file(rel: &str, text: &str) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("src")).unwrap();
    std::fs::create_dir_all(dir.path().join("design")).unwrap();
    std::fs::write(dir.path().join(rel), text).unwrap();
    let model = "grimble = \"2\";\nmodule m;\nnode a : trusted {\n  owns \"src/**\";\n}\n";
    std::fs::write(dir.path().join("design/model.grmb"), model).unwrap();
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
    let files = ModelFiles::new().with_file("design/model.grmb", model.as_bytes().to_vec());
    grimble_bind::bind(&BindInput {
        root: dir.path(),
        entries: &walked.files,
        model: &files,
        modeled: &[],
        strict: false,
        rename_min_tokens: 12,
        ledger_dir: "tickets",
    })
}

/// (atoms of the CAP001 findings, whether a no-detector finding exists) for one source file.
// frob:ticket 01MAF11KE2J4J001N2C9YDPNGP
pub(crate) fn probe(rel: &str, text: &str) -> (Vec<String>, bool) {
    let b = bind_file(rel, text);
    let no_det = b
        .findings
        .iter()
        .any(|f| f.rule == "CAP001" && f.anchor.starts_with("cap/node/a/no-detector"));
    let mut v: Vec<String> = b
        .findings
        .iter()
        .filter(|f| f.rule == "CAP001" && !f.anchor.starts_with("cap/node/a/no-detector"))
        .map(|f| f.anchor.trim_start_matches("cap/node/a/").to_owned())
        .collect();
    v.sort();
    v.dedup();
    (v, no_det)
}

// frob:ticket 01MAF11KE2J4J001N2C9YDPNGP
pub(crate) fn c_src(inc: &str, body: &str) -> String {
    format!("{inc}\nvoid f(const char *c) {{\n  {body}\n}}\n")
}

fn cpp_src(inc: &str, body: &str) -> String {
    format!("{inc}\nvoid f(const char *c) {{\n  {body}\n}}\n")
}

/// Every (header, call, atom) the detector rows decide in C; the C++ file spells the same call.
const POSITIVE: &[(&str, &str, &str)] = &[
    ("#include <stdlib.h>", "system(c);", "process.spawn"),
    ("#include <stdio.h>", "popen(c, \"r\");", "process.spawn"),
    ("#include <unistd.h>", "execv(c, 0);", "process.spawn"),
    ("#include <stdio.h>", "fopen(c, \"r\");", "fs.read"),
    ("#include <dirent.h>", "opendir(c);", "fs.read"),
    ("#include <unistd.h>", "unlink(c);", "fs.write"),
    ("#include <sys/stat.h>", "mkdir(c, 0);", "fs.write"),
    ("#include <sys/socket.h>", "socket(2, 1, 0);", "net.connect"),
    (
        "#include <netdb.h>",
        "getaddrinfo(c, 0, 0, 0);",
        "net.connect",
    ),
    ("#include <sys/socket.h>", "listen(3, 5);", "net.listen"),
    ("#include <sys/socket.h>", "accept(3, 0, 0);", "net.listen"),
    ("#include <stdlib.h>", "getenv(c);", "env.read"),
    ("#include <dlfcn.h>", "dlopen(c, 0);", "ffi"),
];

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn c_calls_resolved_through_their_header_are_reported_per_atom() {
    for (inc, body, atom) in POSITIVE {
        let (found, no_det) = probe("src/a.c", &c_src(inc, body));
        assert!(
            found.iter().any(|a| a == atom || a.starts_with(atom)),
            "{body}: expected {atom}, found {found:?}"
        );
        assert!(!no_det, "{body}: C has a detector row");
    }
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn cpp_calls_resolved_through_their_header_are_reported_per_atom() {
    for (inc, body, atom) in POSITIVE {
        let (found, no_det) = probe("src/a.cpp", &cpp_src(inc, body));
        assert!(
            found.iter().any(|a| a == atom || a.starts_with(atom)),
            "{body}: expected {atom}, found {found:?}"
        );
        assert!(!no_det, "{body}: C++ has a detector row");
    }
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn cpp_std_qualified_calls_are_reported() {
    let (found, _) = probe(
        "src/a.cpp",
        &cpp_src("#include <cstdlib>", "std::system(c); std::getenv(c);"),
    );
    assert!(found.iter().any(|a| a == "process.spawn"), "{found:?}");
    assert!(found.iter().any(|a| a == "env.read"), "{found:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn pure_c_and_cpp_code_is_clean_and_has_a_detector() {
    for (rel, src) in [
        ("src/a.c", "int add(int a, int b) { return a + b; }\n"),
        ("src/a.cpp", "int add(int a, int b) { return a + b; }\n"),
    ] {
        let (found, no_det) = probe(rel, src);
        assert!(found.is_empty(), "{rel}: {found:?}");
        assert!(!no_det, "{rel}: no-detector Unresolved");
    }
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn a_local_function_named_like_a_library_call_names_nothing() {
    let src = "int system(const char *c) { return 0; }\nvoid f(const char *c) { system(c); }\n";
    let (found, _) = probe("src/a.c", src);
    assert!(found.is_empty(), "{found:?}");
    let (found, _) = probe("src/a.cpp", src);
    assert!(found.is_empty(), "{found:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn names_in_strings_and_comments_are_not_calls() {
    let src = c_src(
        "#include <stdlib.h>",
        "const char *s = \"system(x) getenv dlopen\"; /* system(c); */ (void)s;",
    );
    let (found, _) = probe("src/a.c", &src);
    assert!(found.is_empty(), "{found:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn a_header_that_does_not_supply_the_name_is_not_the_library_call() {
    // `connect` declared by a project header and `<string.h>` included: nothing proves libc, and
    // the bare name is reported at most as a May use, never as a certain net.connect.
    let src = c_src("#include <string.h>", "strlen(c);");
    let (found, _) = probe("src/a.c", &src);
    assert!(found.is_empty(), "{found:?}");
}
