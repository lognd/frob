//! CAP001 for C and C++ clock, rng, exit, stdio, env.write and thread: each atom has positive and
//! negative fixtures in both languages, and a use is reported at the atom it names, never at a
//! neighbour. The detector rows themselves are pinned in `gob-ir` `c_detectors`.

// frob:ticket 01MAF11KE2J4J001N2C9YDPNGP

use super::caps_c::{c_src, probe};

/// (header, body, atom) found in both C and C++.
const BOTH: &[(&str, &str, &str)] = &[
    ("#include <time.h>", "time(0);", "clock"),
    (
        "#include <time.h>",
        "struct timespec t; clock_gettime(1, &t);",
        "clock",
    ),
    (
        "#include <sys/time.h>",
        "struct timeval t; gettimeofday(&t, 0);",
        "clock",
    ),
    ("#include <unistd.h>", "sleep(1);", "clock"),
    ("#include <stdlib.h>", "(void)rand();", "rng"),
    ("#include <stdlib.h>", "(void)random();", "rng"),
    (
        "#include <sys/random.h>",
        "char b[4]; getrandom(b, 4, 0);",
        "rng",
    ),
    ("#include <stdlib.h>", "exit(1);", "exit"),
    ("#include <stdlib.h>", "abort();", "exit"),
    ("#include <stdlib.h>", "_Exit(1);", "exit"),
    ("#include <stdio.h>", "printf(\"x\");", "stdio.write"),
    ("#include <stdio.h>", "puts(c);", "stdio.write"),
    (
        "#include <stdio.h>",
        "fprintf(stderr, \"x\");",
        "stdio.write",
    ),
    (
        "#include <stdio.h>",
        "int x; scanf(\"%d\", &x);",
        "stdio.read",
    ),
    ("#include <stdio.h>", "(void)getchar();", "stdio.read"),
    (
        "#include <stdio.h>",
        "char b[8]; fgets(b, 8, stdin);",
        "stdio.read",
    ),
    ("#include <stdlib.h>", "setenv(\"A\", c, 1);", "env.write"),
    ("#include <stdlib.h>", "putenv((char *)c);", "env.write"),
    (
        "#include <pthread.h>",
        "pthread_t t; pthread_create(&t, 0, 0, 0);",
        "thread",
    ),
];

/// (header, body, atom) found in C++ only: objects and types `std` alone provides.
const CPP_ONLY: &[(&str, &str, &str)] = &[
    ("#include <iostream>", "std::cout << 1;", "stdio.write"),
    ("#include <iostream>", "std::cerr << c;", "stdio.write"),
    ("#include <iostream>", "int x; std::cin >> x;", "stdio.read"),
    (
        "#include <chrono>",
        "auto t = std::chrono::system_clock::now(); (void)t;",
        "clock",
    ),
    (
        "#include <chrono>",
        "auto t = std::chrono::steady_clock::now(); (void)t;",
        "clock",
    ),
    (
        "#include <thread>",
        "std::this_thread::sleep_for(std::chrono::seconds(1));",
        "clock",
    ),
    ("#include <random>", "std::random_device rd;", "rng"),
    (
        "#include <thread>",
        "std::thread t([] {}); t.join();",
        "thread",
    ),
    ("#include <future>", "auto r = std::async([] {});", "thread"),
    ("#include <cstdlib>", "std::exit(1); std::abort();", "exit"),
    ("#include <ctime>", "std::time(nullptr);", "clock"),
    ("#include <cstdio>", "std::printf(\"x\");", "stdio.write"),
    (
        "#include <iostream>\nusing namespace std;",
        "cout << 1;",
        "stdio.write",
    ),
    (
        "#include <thread>\nusing namespace std;",
        "thread t([] {}); t.join();",
        "thread",
    ),
];

fn found(rel: &str, inc: &str, body: &str) -> Vec<String> {
    probe(rel, &c_src(inc, body)).0
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn c_clock_rng_exit_stdio_env_write_and_thread_are_reported_at_their_atom() {
    for (inc, body, atom) in BOTH {
        let (f, no_det) = probe("src/a.c", &c_src(inc, body));
        assert!(
            f.iter().any(|a| a == atom),
            "{body}: expected {atom}, found {f:?}"
        );
        assert!(!no_det, "{body}: C has a detector row for {atom}");
    }
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn cpp_clock_rng_exit_stdio_env_write_and_thread_are_reported_at_their_atom() {
    for (inc, body, atom) in BOTH.iter().chain(CPP_ONLY) {
        let (f, no_det) = probe("src/a.cpp", &c_src(inc, body));
        assert!(
            f.iter().any(|a| a == atom),
            "{body}: expected {atom}, found {f:?}"
        );
        assert!(!no_det, "{body}: C++ has a detector row for {atom}");
    }
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn a_use_is_reported_at_its_own_atom_and_no_other() {
    for (rel, inc, body, only) in [
        ("src/a.c", "#include <stdlib.h>", "exit(1);", "exit"),
        (
            "src/a.c",
            "#include <stdio.h>",
            "printf(\"x\");",
            "stdio.write",
        ),
        ("src/a.c", "#include <stdlib.h>", "(void)rand();", "rng"),
        (
            "src/a.cpp",
            "#include <iostream>",
            "std::cout << 1;",
            "stdio.write",
        ),
        (
            "src/a.cpp",
            "#include <thread>",
            "std::thread t([] {}); t.join();",
            "thread",
        ),
    ] {
        assert_eq!(
            found(rel, inc, body),
            vec![only.to_owned()],
            "{rel}: {body}"
        );
    }
}

/// Code that names nothing in the new vocabulary: a library name used as an ordinary identifier,
/// the same function on a file, and the neighbouring atom's call.
const NEGATIVE_BOTH: &[(&str, &str, &str)] = &[
    // clock
    ("#include <time.h>", "int time = 3; (void)time;", "clock"),
    (
        "#include <time.h>",
        "const char *s = \"time(0) sleep(1)\"; (void)s;",
        "clock",
    ),
    // rng
    ("#include <stdlib.h>", "int rand = c[0]; (void)rand;", "rng"),
    (
        "#include <stdlib.h>",
        "/* rand(); random(); */ (void)c;",
        "rng",
    ),
    // exit
    ("#include <stdlib.h>", "int exit = 1; (void)exit;", "exit"),
    ("#include <string.h>", "(void)strlen(c);", "exit"),
    // stdio.write: a file is not standard output
    (
        "#include <stdio.h>",
        "FILE *p = 0; fprintf(p, \"x\");",
        "stdio.write",
    ),
    (
        "#include <stdio.h>",
        "char b[8]; snprintf(b, 8, \"x\");",
        "stdio.write",
    ),
    // stdio.read: a file is not standard input
    (
        "#include <stdio.h>",
        "FILE *p = 0; char b[8]; fgets(b, 8, p);",
        "stdio.read",
    ),
    (
        "#include <stdio.h>",
        "char b[8]; fgets(b, 8, stdout);",
        "stdio.read",
    ),
    // env.write: reading is not writing
    ("#include <stdlib.h>", "(void)getenv(c);", "env.write"),
    (
        "#include <stdlib.h>",
        "int setenv = 1; (void)setenv;",
        "env.write",
    ),
    // thread
    (
        "#include <pthread.h>",
        "pthread_t t = 0; (void)t;",
        "thread",
    ),
];

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn c_and_cpp_code_that_does_not_use_the_atom_is_not_reported_for_it() {
    for rel in ["src/a.c", "src/a.cpp"] {
        for (inc, body, atom) in NEGATIVE_BOTH {
            let f = found(rel, inc, body);
            assert!(
                !f.iter().any(|a| a == atom),
                "{rel} {body}: {atom} wrongly found in {f:?}"
            );
        }
    }
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn cpp_names_that_are_not_the_std_library_are_not_reported() {
    for (inc, body, atom) in [
        // a project's own namespace
        (
            "#include <thread>\nnamespace my { struct thread {}; }",
            "my::thread t; (void)t;",
            "thread",
        ),
        (
            "#include <iostream>\nnamespace my { extern int cout; }",
            "my::cout = 1;",
            "stdio.write",
        ),
        // std members that are not spawns or clocks
        (
            "#include <thread>",
            "unsigned n = std::thread::hardware_concurrency(); (void)n;",
            "thread",
        ),
        (
            "#include <chrono>",
            "auto d = std::chrono::seconds(1); (void)d;",
            "clock",
        ),
        // a local that shadows the std name
        (
            "#include <iostream>",
            "int cout = 1; (void)cout;",
            "stdio.write",
        ),
        (
            "#include <iostream>\nusing namespace std;",
            "int cin = 1; (void)cin;",
            "stdio.read",
        ),
        // a file stream is not standard output
        (
            "#include <fstream>",
            "std::ofstream o(c); o << 1;",
            "stdio.write",
        ),
    ] {
        let f = found("src/a.cpp", inc, body);
        assert!(
            !f.iter().any(|a| a == atom),
            "{body}: {atom} wrongly found in {f:?}"
        );
    }
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn a_bare_std_name_without_using_namespace_std_is_not_the_library() {
    for (inc, body, atom) in [
        (
            "#include <iostream>",
            "int cout = 0; (void)cout;",
            "stdio.write",
        ),
        (
            "#include <thread>",
            "int thread = 0; (void)thread;",
            "thread",
        ),
    ] {
        let f = found("src/a.cpp", inc, body);
        assert!(!f.iter().any(|a| a == atom), "{body}: {f:?}");
    }
}
