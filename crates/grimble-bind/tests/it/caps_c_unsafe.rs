//! CAP001 for C and C++ `unsafe` and `code.eval`: inline asm, setjmp, volatile pointer casts and
//! `reinterpret_cast` are `unsafe`; `system` and `popen` are `code.eval` as well as `process.spawn`;
//! `dlopen` stays `ffi` and is not `code.eval`.

// frob:ticket 01MAF11M462CFNMB9ZVAVCQNAG

use super::caps_c::{c_src, probe};

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn unsafe_constructs_are_reported_in_c_and_cpp() {
    let cases = [
        ("", "__asm__ volatile(\"nop\");"),
        ("", "asm(\"nop\");"),
        (
            "#include <setjmp.h>",
            "jmp_buf b; if (setjmp(b)) { longjmp(b, 1); }",
        ),
        ("", "*(volatile unsigned *)0x40000000 = 1;"),
    ];
    for rel in ["src/a.c", "src/a.cpp"] {
        for (inc, body) in cases {
            let (found, no_det) = probe(rel, &c_src(inc, body));
            assert!(
                found.iter().any(|a| a == "unsafe"),
                "{rel} {body}: {found:?}"
            );
            assert!(!no_det, "{rel} {body}: has a detector");
        }
    }
    let (found, _) = probe(
        "src/a.cpp",
        &c_src("", "auto p = reinterpret_cast<const int *>(c); (void)p;"),
    );
    assert!(found.iter().any(|a| a == "unsafe"), "{found:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn safe_code_and_lookalikes_are_not_unsafe() {
    let cases = [
        "int x = 1; (void)x;",
        "long l = (long)c; (void)l;",
        "const char *s = \"asm longjmp volatile\"; (void)s; /* asm(\"x\"); */",
    ];
    for rel in ["src/a.c", "src/a.cpp"] {
        for body in cases {
            let (found, _) = probe(rel, &c_src("", body));
            assert!(
                !found.iter().any(|a| a == "unsafe"),
                "{rel} {body}: {found:?}"
            );
        }
    }
    // C has no reinterpret_cast: the C++ keyword is not read in a C file
    let (found, _) = probe(
        "src/a.c",
        &c_src("", "int *p = reinterpret_cast<int *>(c);"),
    );
    assert!(!found.iter().any(|a| a == "unsafe"), "{found:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn system_and_popen_are_code_eval_and_process_spawn_but_dlopen_is_only_ffi() {
    for rel in ["src/a.c", "src/a.cpp"] {
        for (inc, body) in [
            ("#include <stdlib.h>", "system(c);"),
            ("#include <stdio.h>", "popen(c, \"r\");"),
        ] {
            let (found, _) = probe(rel, &c_src(inc, body));
            assert!(
                found.iter().any(|a| a.starts_with("code.eval")),
                "{rel} {body}: {found:?}"
            );
            assert!(
                found.iter().any(|a| a == "process.spawn"),
                "{rel} {body}: {found:?}"
            );
        }
        let (found, _) = probe(rel, &c_src("#include <dlfcn.h>", "dlopen(c, 0);"));
        assert!(found.iter().any(|a| a == "ffi"), "{rel}: {found:?}");
        assert!(
            !found.iter().any(|a| a.starts_with("code.eval")),
            "{rel}: {found:?}"
        );
        // exec runs a named program, it does not interpret a string
        let (found, _) = probe(rel, &c_src("#include <unistd.h>", "execv(c, 0);"));
        assert!(
            !found.iter().any(|a| a.starts_with("code.eval")),
            "{rel}: {found:?}"
        );
    }
    let (found, _) = probe("src/a.cpp", &c_src("#include <cstdlib>", "std::system(c);"));
    assert!(
        found.iter().any(|a| a.starts_with("code.eval")),
        "{found:?}"
    );
}
