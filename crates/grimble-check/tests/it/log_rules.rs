//! LOG001 and LOG002: symbolic direct-output detection per language, with aliased, re-exported
//! and negative (shadowed, string, comment) fixtures.

// frob:ticket 01M5XMR67K19SFAWNTDJKKJPTT
// frob:ticket 01M6AGNFQ8SCGSVJYRAFMRFH43

use std::path::Path;

use grimble_check::{CheckOptions, run, sibling_document};

/// The `rule` findings of a repo made of `files` (a `grimble.toml` is added).
fn findings(rule: &str, files: &[(&str, &str)]) -> Vec<serde_json::Value> {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("grimble.toml"), "[check]\n").unwrap();
    for (rel, text) in files {
        let path = dir.path().join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    let r = run(Path::new(dir.path()), &CheckOptions::default()).unwrap();
    let doc = sibling_document(&r);
    doc["findings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|f| f["rule"] == rule)
        .cloned()
        .collect()
}

/// Run only the LOG pass over `files` (bypasses the shared pipeline, whose C# symbol graph
/// overflows the stack on `using static`).
fn direct(files: &[(&str, &str)]) -> Vec<grimble_lints::pass::PathFinding> {
    use grimble_check::config::{default_log_exempt, default_log_modules};
    use grimble_check::log::pass::{LogOptions, analyze};
    let files: Vec<_> = files
        .iter()
        .map(|(path, text)| grimble_lints::pass::PathFile {
            path,
            language: gob_languages::Language::detect(path).unwrap(),
            text,
        })
        .collect();
    let opts = LogOptions {
        modules: default_log_modules(),
        exempt: default_log_exempt(),
        extra_crates: vec![],
    };
    analyze(&files, &opts)
        .findings
        .into_iter()
        .filter(|f| f.rule == "LOG001")
        .collect()
}

/// Assert LOG001 finds `n` hits in a single file `name`.
fn hits(name: &str, text: &str, n: usize) {
    let found = findings("LOG001", &[(name, text)]);
    assert_eq!(found.len(), n, "{name}: {text}\n{found:#?}");
}

// frob:tests crates/grimble-check/src/log/pass.rs::analyze
// frob:tests crates/grimble-check/src/log/engine.rs::State.txt
// frob:tests crates/grimble-check/src/log/engine.rs::State.push
// frob:tests crates/grimble-check/src/log/engine.rs::State.bind
// frob:tests crates/grimble-check/src/log/engine.rs::State.lookup
// frob:tests crates/grimble-check/src/log/engine.rs::State.note
// frob:tests crates/grimble-check/src/log/engine.rs::State.hit_call
// frob:tests crates/grimble-check/src/log/engine.rs::kids
// frob:tests crates/grimble-check/src/log/engine.rs::all_kids
// frob:tests crates/grimble-check/src/log/catalogue.rs::Group.first_ref
#[test]
fn python_direct_output_atoms_fire() {
    let cases = [
        "print('x')\n",
        "import sys as s\ns.stdout.write('x')\n",
        "from sys import stdout as o\no.write('x')\n",
        "p = print\np('x')\n",
        "import sys\ngetattr(sys, 'stdout').write('x')\n",
        "import builtins\nbuiltins.print('x')\n",
        "import os\nos.write(1, b'x')\n",
        "import os\nos.fdopen(1, 'w')\n",
        "open('/dev/stdout', 'w')\n",
        "import subprocess\nsubprocess.run(['ls'])\n",
        "import traceback\ntraceback.print_exc()\n",
        "import pprint\npprint.pprint({})\n",
        "import warnings\nwarnings.warn('x')\n",
        "import logging\nh = logging.StreamHandler()\n",
        "import logging\nh = logging.FileHandler('a.log')\n",
        "import contextlib, io\nwith contextlib.redirect_stdout(io.StringIO()):\n    pass\n",
        "import sys\nsys.__stderr__.write('x')\n",
        "import sys\nsys.stderr.writelines(['x'])\n",
        "import sys\nsys.stdout.flush()\n",
    ];
    for c in cases {
        let found = findings("LOG001", &[("app.py", c)]);
        assert!(!found.is_empty(), "expected a hit for: {c}");
    }
}

// frob:ticket 01M9M05AK33KGPJ0N1PBKQAKA1
// frob:tests crates/grimble-check/src/log/lang_python.rs::member_children
#[test]
fn python_attribute_named_print_is_not_the_builtin() {
    hits(
        "app.py",
        "def f(o):\n    o.print('x')\n    return o.print\n",
        0,
    );
    hits("app.py", "def f(o):\n    print(o)\n", 1);
}

// frob:ticket 01M6BNZWXFPCJDSEA0R2ZY6EDP
// frob:tests crates/grimble-check/src/log/catalogue.rs::Atom.conditions_hold
#[test]
fn python_captured_subprocess_is_clean() {
    let cap = "import subprocess\nr = subprocess.run(['ls'], capture_output=True)\nx = r.stdout\n";
    hits("app.py", cap, 0);
    hits("app.py", &cap.replace("True", "False"), 1);
    hits("app.py", "import subprocess\nsubprocess.run(['ls'])\n", 1);
}

// frob:tests crates/grimble-check/src/log/lang_python.rs::scan
#[test]
fn python_negatives_are_clean() {
    hits("app.py", "def f(print):\n    return print('x')\n", 0);
    hits("app.py", "s = \"print('x')\"\n", 0);
    hits("app.py", "# print('x')\nx = 1\n", 0);
    hits("app.py", "import sys\nprint = len\nx = print('abc')\n", 0);
    hits("app.py", "x = open('data.txt')\n", 0);
}

// frob:tests crates/grimble-check/src/log/catalogue.rs::Catalogue
#[test]
fn file_writes_by_path_are_advisory() {
    hits("app.py", "open('out.txt', 'w').write('x')\n", 0);
    hits(
        "app.py",
        "from pathlib import Path\nPath('a').write_text('x')\n",
        0,
    );
    hits(
        "app.rs",
        "fn f() { let _ = std::fs::write(\"a\", \"b\"); }\n",
        0,
    );
    hits(
        "app.js",
        "const fs = require('fs');\nfs.writeFileSync('a', 'b');\n",
        0,
    );
    hits(
        "app.py",
        "import logging\nlogging.FileHandler('a.log')\n",
        1,
    );
}

// frob:tests crates/grimble-check/src/log/catalogue.rs::Group
#[test]
fn chained_and_variable_file_writes_are_advisory() {
    hits(
        "app.rs",
        "fn f(p: &std::path::Path, s: &str) { std::fs::write(p, s).unwrap(); }\n",
        0,
    );
    hits(
        "app.rs",
        "fn f(p: &std::path::Path, s: &str) -> Result<(), String> { std::fs::write(p, s).map_err(|e| e.to_string()) }\n",
        0,
    );
}

// frob:ticket 01M6B0TE2FBPF0HBFSHZQ8Q0K0
// frob:tests crates/grimble-check/src/log/catalogue.rs::Group
// frob:tests crates/grimble-check/src/log/catalogue.rs::Group.shadowed_by_advisory
// frob:tests crates/grimble-check/src/log/engine.rs::State.hit_ref
#[test]
fn stream_queries_are_advisory_but_writes_still_fire() {
    hits(
        "app.rs",
        "use std::io::IsTerminal;\nfn f() -> bool { std::io::stdout().is_terminal() }\n",
        0,
    );
    hits(
        "app.rs",
        "use std::io::IsTerminal;\nfn f() -> bool { std::io::stderr().is_terminal() }\n",
        0,
    );
    hits(
        "app.rs",
        "fn f() { let _l = std::io::stdout().lock(); }\n",
        0,
    );
    hits("app.rs", "fn f() { println!(\"x\"); }\n", 1);
    hits("app.rs", "fn f() { let _o = std::io::stdout(); }\n", 1);
    hits("app.py", "import sys\nx = sys.stdout.isatty()\n", 0);
    hits("app.py", "import sys\nsys.stdout.write('x')\n", 1);
    hits("app.py", "print('x')\n", 1);
}

// frob:ticket 01M6BNZX0P141Y74ECBHNDEJ62
// frob:tests crates/grimble-check/src/log/lang_rust.rs::scan
#[test]
fn rust_stored_and_passed_handles_only_queried_are_advisory() {
    hits(
        "app.rs",
        "fn f() -> bool { is_tty(&std::io::stdout()) }\n",
        0,
    );
    hits(
        "app.rs",
        "fn f() -> bool { gob::is_terminal(&std::io::stderr()) }\n",
        0,
    );
    hits(
        "app.rs",
        "use std::io::IsTerminal;\nfn f() -> bool { let o = std::io::stdout(); o.is_terminal() }\n",
        0,
    );
    hits(
        "app.rs",
        "fn f() -> bool { let o = std::io::stdout(); is_tty(&o) }\n",
        0,
    );
    hits(
        "app.rs",
        "use std::io::{IsTerminal, Write};\nfn f() -> bool { let mut o = std::io::stdout(); o.write_all(b\"x\").ok(); o.is_terminal() }\n",
        1,
    );
    hits("app.rs", "fn f() { let _o = std::io::stdout(); }\n", 1);
    hits("app.rs", "fn f() { show(&std::io::stdout()); }\n", 1);
}

// frob:tests crates/grimble-check/src/log/engine.rs::Project
#[test]
fn python_reexported_wrapper_is_followed() {
    let found = findings(
        "LOG001",
        &[
            ("util.py", "say = print\n"),
            ("app.py", "from util import say\nsay('x')\n"),
        ],
    );
    assert!(found.iter().any(|f| f["file"] == "app.py"), "{found:#?}");
}

// frob:tests crates/grimble-check/src/log/lang_rust.rs::scan
#[test]
fn rust_atoms_fire_and_negatives_are_clean() {
    hits("src/a.rs", "fn f() { println!(\"x\"); }\n", 1);
    hits("src/a.rs", "fn f() { eprintln!(\"x\"); dbg!(1); }\n", 2);
    hits(
        "src/a.rs",
        "use std::io::stdout as out;\nfn f() { let _ = out(); }\n",
        1,
    );
    hits(
        "src/a.rs",
        "macro_rules! m { () => {} }\nfn f() { let s = \"println!(1)\"; }\n",
        0,
    );
    hits("src/a.rs", "// println!(\"x\")\nfn f() {}\n", 0);
    hits(
        "src/a.rs",
        "fn f() { let println = 1; let _ = println; }\n",
        0,
    );
}

// frob:tests crates/grimble-check/src/log/lang_rust.rs::scan
#[test]
fn rust_reexported_alias_is_followed() {
    let found = findings(
        "LOG001",
        &[
            ("src/lib.rs", "pub mod util;\npub mod app;\n"),
            ("src/util.rs", "pub use std::io::stdout as out;\n"),
            (
                "src/app.rs",
                "use crate::util::out;\nfn f() { let _ = out(); }\n",
            ),
        ],
    );
    assert!(
        found.iter().any(|f| f["file"] == "src/app.rs"),
        "{found:#?}"
    );
}

// frob:tests crates/grimble-check/src/log/lang_js.rs::scan
#[test]
fn javascript_family_fires_and_negatives_are_clean() {
    for name in ["a.js", "a.ts", "a.jsx", "a.tsx"] {
        hits(name, "console.log('x');\n", 1);
        hits(name, "const log = console.log;\nlog('x');\n", 1);
        hits(name, "const { error } = console;\nerror('x');\n", 1);
        hits(name, "globalThis.console.warn('x');\n", 1);
        hits(name, "process.stdout.write('x');\n", 1);
        hits(name, "function f(console) { console.log('x'); }\n", 0);
        hits(name, "const s = \"console.log('x')\";\n", 0);
        hits(name, "// console.log('x')\nconst a = 1;\n", 0);
    }
}

// frob:tests crates/grimble-check/src/log/lang_js.rs::scan
#[test]
fn javascript_reexported_wrapper_is_followed() {
    let found = findings(
        "LOG001",
        &[
            ("util.js", "export const log = console.log;\n"),
            ("app.js", "import { log } from './util';\nlog('x');\n"),
        ],
    );
    assert!(found.iter().any(|f| f["file"] == "app.js"), "{found:#?}");
}

// frob:tests crates/grimble-check/src/log/lang_csharp.rs::scan
#[test]
fn csharp_atoms_fire_and_negatives_are_clean() {
    hits(
        "A.cs",
        "class A { void F() { System.Console.WriteLine(\"x\"); } }\n",
        1,
    );
    hits(
        "A.cs",
        "using System;\nclass A { void F() { Console.Write(\"x\"); } }\n",
        1,
    );
    hits(
        "A.cs",
        "using C = System.Console;\nclass A { void F() { C.WriteLine(\"x\"); } }\n",
        1,
    );
    let t = "using static System.Console;\nclass A { void F() { WriteLine(\"x\"); } }\n";
    assert_eq!(direct(&[("A.cs", t)]).len(), 1);
    hits(
        "A.cs",
        "class A { void F(int Console) { var s = \"Console.WriteLine\"; } }\n",
        0,
    );
    hits("A.cs", "// System.Console.WriteLine(1)\nclass A { }\n", 0);
}

// frob:tests crates/grimble-check/src/log/lang_csharp.rs::global_usings
// frob:tests crates/grimble-check/src/log/catalogue.rs::Group.any_atom
// frob:tests crates/grimble-check/src/log/catalogue.rs::Atom.is_prefix
#[test]
fn csharp_global_using_static_is_followed() {
    let found = direct(&[
        ("G.cs", "global using static System.Console;\n"),
        ("A.cs", "class A { void F() { WriteLine(\"x\"); } }\n"),
    ]);
    assert!(found.iter().any(|f| f.file == "A.cs"), "{found:#?}");
}

// frob:tests crates/grimble-check/src/log/pass.rs::analyze
// frob:tests crates/grimble-check/src/log/engine.rs::logging_roots
// frob:tests crates/grimble-check/src/host.rs::LogHost.log_subjects_of
#[test]
fn log002_requires_a_logging_crate() {
    let without = findings("LOG002", &[("app.py", "print('x')\n")]);
    assert_eq!(without.len(), 1, "{without:#?}");
    let with = findings(
        "LOG002",
        &[
            ("app.py", "print('x')\n"),
            ("setup.py", "import logging\nlogging.basicConfig()\n"),
        ],
    );
    assert!(with.is_empty(), "{with:#?}");
}

// frob:ticket 01M9QGPZ0WX3TC2TYFSK6PQ3V7
// frob:tests crates/grimble-check/src/log/pass.rs::analyze
#[test]
fn log002_does_not_fire_on_the_logging_module_itself() {
    let found = findings(
        "LOG002",
        &[("log/sink.py", "print('x')\n"), ("app.py", "x = 1\n")],
    );
    assert!(found.is_empty(), "{found:#?}");
}

// frob:tests crates/grimble-check/src/log/pass.rs::analyze
#[test]
fn logging_module_and_tests_are_not_judged() {
    let found = findings(
        "LOG001",
        &[
            ("log/sink.py", "print('x')\n"),
            ("tests/test_a.py", "print('x')\n"),
            ("app.py", "x = 1\n"),
        ],
    );
    assert!(found.is_empty(), "{found:#?}");
}

// frob:tests crates/grimble-check/src/log/pass.rs::analyze
#[test]
fn finding_message_tells_agents_and_humans() {
    let found = findings("LOG001", &[("app.py", "print('x')\n")]);
    let msg = found[0]["message"].as_str().unwrap();
    assert!(msg.contains("frob:waive LOG001"), "{msg}");
    assert!(msg.contains("Agents"), "{msg}");
}

// frob:ticket 01M6422ZYR690QV4JF17VYCFGM
// frob:tests crates/grimble-check/src/log/lang_python.rs::scan
// frob:tests crates/grimble-check/src/log/engine.rs::State.name
#[test]
fn p04_python_nfkc_spellings_of_output_atoms_fire() {
    // Fullwidth `print`, fullwidth `sys`, and a fullwidth `import` alias all name the ASCII symbol.
    for c in [
        "\u{ff50}\u{ff52}\u{ff49}\u{ff4e}\u{ff54}('x')\n",
        "import \u{ff53}\u{ff59}\u{ff53}\n\u{ff53}\u{ff59}\u{ff53}.stdout.write('x')\n",
        "import sys\nsys.\u{ff53}tdout.write('x')\n",
        "p = \u{ff50}rint\np('x')\n",
    ] {
        let found = findings("LOG001", &[("app.py", c)]);
        assert!(!found.is_empty(), "expected a hit for: {c}");
    }
    // A string that merely contains the fullwidth spelling is not code.
    hits(
        "app.py",
        "s = \"\u{ff50}\u{ff52}\u{ff49}\u{ff4e}\u{ff54}('x')\"\n",
        0,
    );
}

/// Split a single JS file's LOG001 results into (resolved hits, unresolved reports).
fn js_log(text: &str) -> (usize, usize) {
    let found = direct(&[("a.js", text)]);
    let unres = found
        .iter()
        .filter(|f| matches!(f.severity, gob_rules::Severity::Unresolved))
        .count();
    (found.len() - unres, unres)
}

// frob:ticket 01M64230KYDRZ7V51SECS763EX
// frob:tests crates/grimble-check/src/log/lang_js.rs::scan
#[test]
fn js_log_computed_members_resolve_or_report() {
    assert_eq!(js_log("console['log']('x');\n"), (1, 0));
    assert_eq!(js_log("const k = 'log';\nconsole[k]('x');\n"), (1, 0));
    assert_eq!(js_log("console['lo' + 'g']('x');\n"), (1, 0));
    assert_eq!(js_log("function f(k) { console[k]('x'); }\n"), (0, 1));
    assert_eq!(js_log("const o = {};\no[k] = 1;\n"), (0, 0));
}

// frob:tests crates/grimble-check/src/log/lang_js.rs::scan
#[test]
fn js_log_escaped_literal_member_names_are_decoded() {
    assert_eq!(js_log("console['l\\x6fg']('x');\n"), (1, 0));
    assert_eq!(js_log("console['l\\u006fg']('x');\n"), (1, 0));
    assert_eq!(js_log("console['l\\u{6f}g']('x');\n"), (1, 0));
    assert_eq!(js_log("console[`l\\x6fg`]('x');\n"), (1, 0));
    assert_eq!(js_log("console['l\\x6fgx']('x');\n"), (0, 0));
}

// frob:tests crates/grimble-check/src/log/lang_csharp.rs::scan
#[test]
fn csharp_a_class_named_like_a_static_import_member_is_not_a_reference() {
    hits(
        "A.cs",
        "using static System.Console;\nclass WriteLine { }\n",
        0,
    );
    hits(
        "A.cs",
        "using static System.Console;\nclass WriteLine { void F() { WriteLine(\"x\"); } }\n",
        1,
    );
}

// frob:ticket 01M64230KYDRZ7V51SECS763EX
// frob:tests crates/grimble-check/src/log/lang_js.rs::scan
#[test]
fn js_log_nested_and_computed_destructuring_resolve() {
    assert_eq!(js_log("const { log } = console;\nlog('x');\n"), (1, 0));
    assert_eq!(
        js_log("const { stdout: { write } } = process;\nwrite('x');\n"),
        (1, 0)
    );
    assert_eq!(
        js_log("const { stdout: { write: w } } = globalThis.process;\nw('x');\n"),
        (1, 0)
    );
    assert_eq!(
        js_log("const { log = noop } = console;\nlog('x');\n"),
        (1, 0)
    );
    assert_eq!(js_log("const { ['log']: l } = console;\nl('x');\n"), (1, 0));
    assert_eq!(
        js_log("function f(k) { const { [k]: l } = console; }\n"),
        (0, 1)
    );
    assert_eq!(
        js_log("const { stdout: { write } } = other;\nwrite('x');\n"),
        (0, 0)
    );
}

// frob:ticket 01M64230KYDRZ7V51SECS763EX
// frob:tests crates/grimble-check/src/log/lang_js.rs::scan
// frob:tests crates/grimble-check/src/log/engine.rs::State.unres
// frob:tests crates/grimble-check/src/log/engine.rs::State.scoped_flags
#[test]
fn js_log_eval_and_function_constructor_are_reported() {
    assert_eq!(js_log("eval(code);\n"), (0, 1));
    assert_eq!(js_log("new Function('return 1')();\n"), (0, 1));
    assert_eq!(js_log("(0, eval)(code);\n"), (0, 1));
    assert_eq!(js_log("const e = eval;\ne(code);\n"), (0, 1));
    assert_eq!(js_log("setTimeout('console.log(1)', 0);\n"), (0, 1));
    assert_eq!(js_log("setTimeout(() => {}, 0);\n"), (0, 0));
    assert_eq!(js_log("function eval2(eval) { eval(1); }\n"), (0, 0));
}

// frob:ticket 01M64230KYDRZ7V51SECS763EX
// frob:tests crates/grimble-check/src/log/lang_js.rs::scan
#[test]
fn js_log_dynamic_import_and_require_resolve_or_report() {
    assert_eq!(js_log("import('node:process').then(p => p);\n"), (0, 0));
    assert_eq!(js_log("const m = import(name);\n"), (0, 1));
    assert_eq!(js_log("const m = require(name);\n"), (0, 1));
    assert_eq!(
        js_log("const p = require('process');\np.stdout.write('x');\n"),
        (1, 0)
    );
    let shadow = "function f(require) { return require(name); }\n";
    assert_eq!(js_log(shadow), (0, 0));
}

// frob:ticket 01M64230KYDRZ7V51SECS763EX
// frob:tests crates/grimble-check/src/log/lang_js.rs::scan
#[test]
fn js_log_process_internals_fire() {
    assert_eq!(js_log("process._rawDebug('x');\n"), (1, 0));
    assert_eq!(
        js_log("const { _rawDebug } = process;\n_rawDebug('x');\n"),
        (1, 0)
    );
    assert_eq!(
        js_log("process.stderr._handle.writeUtf8String(r, 'x');\n"),
        (1, 0)
    );
    assert_eq!(
        js_log("const o = { _rawDebug() {} };\no._rawDebug('x');\n"),
        (0, 0)
    );
}

// frob:ticket 01M64230KYDRZ7V51SECS763EX
// frob:tests crates/grimble-check/src/log/lang_js.rs::scan
#[test]
fn js_log_require_through_a_variable_is_followed() {
    assert_eq!(
        js_log("const r = require;\nr('process').stdout.write('x');\n"),
        (1, 0)
    );
    assert_eq!(
        js_log(
            "const { createRequire } = require('module');\nconst require = createRequire(u);\nrequire('process').stdout.write('x');\n"
        ),
        (1, 0)
    );
    assert_eq!(
        js_log("const s = 'process';\nrequire(s).stdout.write('x');\n"),
        (1, 0)
    );
}

// frob:ticket 01M64230KYDRZ7V51SECS763EX
// frob:tests crates/grimble-check/src/log/lang_js.rs::scan
#[test]
fn js_log_parameter_defaults_alias_output_symbols() {
    assert_eq!(
        js_log("function f(log = console.log) { log('x'); }\n"),
        (1, 0)
    );
    assert_eq!(
        js_log("const f = (log = console.log) => log('x');\n"),
        (1, 0)
    );
    assert_eq!(
        js_log("function f({ log } = console) { log('x'); }\n"),
        (1, 0)
    );
    assert_eq!(js_log("function f(log = noop) { log('x'); }\n"), (0, 0));
}

// frob:ticket 01M64230KYDRZ7V51SECS763EX
// frob:tests crates/grimble-check/src/log/lang_js.rs::scan
#[test]
fn js_log_reflect_forms_resolve_or_report() {
    assert_eq!(js_log("Reflect.get(console, 'log')('x');\n"), (1, 0));
    assert_eq!(
        js_log("Reflect.apply(console.log, console, ['x']);\n"),
        (1, 0)
    );
    assert_eq!(
        js_log("function f(k) { Reflect.get(console, k)('x'); }\n"),
        (0, 1)
    );
    assert_eq!(js_log("Reflect.get(obj, 'log')('x');\n"), (0, 0));
}

// frob:ticket 01M64230KYDRZ7V51SECS763EX
// frob:tests crates/grimble-check/src/log/lang_js.rs::scan
#[test]
fn js_log_with_blocks_resolve_or_report() {
    assert_eq!(js_log("with (console) { log('x'); }\n"), (1, 0));
    assert_eq!(js_log("with (Math) { max(1, 2); }\n"), (0, 0));
    assert_eq!(js_log("function f(o) { with (o) { log('x'); } }\n"), (0, 1));
}

// frob:ticket 01M64230KYDRZ7V51SECS763EX
// frob:tests crates/grimble-check/src/log/lang_js.rs::scan
// frob:tests crates/grimble-check/src/log/catalogue.rs::Group.fd_unresolved
#[test]
fn js_log_fs_write_to_a_standard_fd() {
    assert_eq!(
        js_log("const fs = require('fs');\nfs.writeSync(1, 'x');\n"),
        (1, 0)
    );
    assert_eq!(
        js_log("const fs = require('fs');\nconst FD = 2;\nfs.writeSync(FD, 'x');\n"),
        (1, 0)
    );
    assert_eq!(
        js_log("const fs = require('fs');\nfs.writeSync(3, 'x');\n"),
        (0, 0)
    );
    assert_eq!(
        js_log("const fs = require('fs');\nfunction f(fd) { fs.writeSync(fd, 'x'); }\n"),
        (0, 1)
    );
}

/// Split one C# file's LOG001 results into (resolved hits, unresolved reports).
fn cs_log(files: &[(&str, &str)]) -> (usize, usize) {
    let found = direct(files);
    let unres = found
        .iter()
        .filter(|f| matches!(f.severity, gob_rules::Severity::Unresolved))
        .count();
    (found.len() - unres, unres)
}

// frob:ticket 01M64230Q2FSG2WXTFT4ENDA4R
// frob:tests crates/grimble-check/src/log/lang_csharp.rs::scan
#[test]
fn cs_log_global_qualified_names_resolve() {
    let one = |t: &str| cs_log(&[("A.cs", t)]);
    assert_eq!(
        one("class A { void M() { global::System.Console.WriteLine(\"x\"); } }"),
        (1, 0)
    );
    assert_eq!(
        one(
            "global using static global::System.Console;\nclass A { void M() { WriteLine(\"x\"); } }"
        ),
        (1, 0)
    );
    assert_eq!(
        one("using C = global::System.Console;\nclass A { void M() { C.WriteLine(\"x\"); } }"),
        (1, 0)
    );
    assert_eq!(
        one("class A { void M() { var o = global::System.Console.Out; } }"),
        (1, 0)
    );
    assert_eq!(
        one("class A { void M() { global::Other.Console.WriteLine(\"x\"); } }"),
        (0, 0)
    );
}

// frob:ticket 01M64230Q2FSG2WXTFT4ENDA4R
// frob:tests crates/grimble-check/src/log/lang_csharp.rs::scan
#[test]
fn cs_log_reflection_resolves_or_reports() {
    let one = |t: &str| {
        cs_log(&[(
            "A.cs",
            &format!("using System;\nclass A {{ void M(string n, object o) {{ {t} }} }}"),
        )])
    };
    assert_eq!(
        one(
            "typeof(Console).GetMethod(\"WriteLine\", new[] { typeof(string) }).Invoke(null, new object[] { \"x\" });"
        ),
        (1, 0)
    );
    assert_eq!(
        one("var m = typeof(System.Console).GetMethod(\"WriteLine\");\nm.Invoke(null, null);"),
        (1, 0)
    );
    assert_eq!(
        one("Type.GetType(\"System.Console\").GetMethod(\"Write\").Invoke(null, null);"),
        (1, 0)
    );
    assert_eq!(
        one("typeof(Console).GetMethod(n).Invoke(null, null);"),
        (0, 1)
    );
    assert_eq!(
        one("Type.GetType(n).GetMethod(\"WriteLine\").Invoke(null, null);"),
        (0, 1)
    );
    assert_eq!(
        one("o.GetType().GetMethod(\"WriteLine\").Invoke(o, null);"),
        (0, 1)
    );
    assert_eq!(
        one("o.GetType().GetMethod(\"Frobnicate\").Invoke(o, null);"),
        (0, 0)
    );
    assert_eq!(
        one("typeof(Math).GetMethod(\"Abs\").Invoke(null, null);"),
        (0, 0)
    );
}

// frob:ticket 01M65DW8H11TED28SHH942NFQ7
// frob:tests crates/grimble-check/src/log/lang_csharp.rs::scan
#[test]
fn cs_log_native_pointers_and_activation_report_unresolved() {
    let one = |t: &str| {
        cs_log(&[(
            "A.cs",
            &format!(
                "using System;\nusing System.Runtime.InteropServices;\nclass A {{ void M(string n, IntPtr h, Type t) {{ {t} }} }}"
            ),
        )])
    };
    // The bound function is a runtime value: always unresolved.
    assert_eq!(
        one("var d = Marshal.GetDelegateForFunctionPointer(h, typeof(Action));"),
        (1, 1)
    );
    // A computed export name could be an output function; a literal that no atom names cannot.
    // (The catalogue call itself is the one resolved hit.)
    assert_eq!(one("var p = NativeLibrary.GetExport(h, n);"), (1, 1));
    assert_eq!(
        one("var p = NativeLibrary.GetExport(h, \"Frobnicate\");"),
        (1, 0)
    );
    assert_eq!(
        one("var d = Delegate.CreateDelegate(typeof(Action), typeof(Console), n);"),
        (0, 1)
    );
    assert_eq!(
        one("var d = Delegate.CreateDelegate(typeof(Action), typeof(Console), \"Frobnicate\");"),
        (0, 0)
    );
    // Activation of a type named by `typeof` is a plain constructor; a computed type is not followed.
    assert_eq!(one("var o = Activator.CreateInstance(typeof(A));"), (0, 0));
    assert_eq!(one("var o = Activator.CreateInstance(t);"), (0, 1));
}

// frob:ticket 01M64230Q2FSG2WXTFT4ENDA4R
// frob:tests crates/grimble-check/src/log/lang_csharp.rs::scan
// frob:tests crates/grimble-check/src/log/lang_csharp.rs::seed
// frob:tests crates/grimble-check/src/log/lang_csharp.rs::declarations
#[test]
fn cs_log_inherited_unity_print_resolves_or_reports() {
    let mono = |t: &str| cs_log(&[("A.cs", t)]);
    assert_eq!(
        mono("using UnityEngine;\nclass A : MonoBehaviour { void M() { print(\"x\"); } }"),
        (1, 0)
    );
    assert_eq!(
        mono(
            "class A : UnityEngine.MonoBehaviour { void M() { this.print(\"x\"); base.print(\"y\"); } }"
        ),
        (2, 0)
    );
    assert_eq!(
        mono("using U = UnityEngine;\nclass A : U.MonoBehaviour { void M() { print(\"x\"); } }"),
        (1, 0)
    );
    assert_eq!(
        mono(
            "using UnityEngine;\nclass A : global::UnityEngine.MonoBehaviour { void M() { print(\"x\"); } }"
        ),
        (1, 0)
    );
    // Indirect inheritance through project classes, across files.
    assert_eq!(
        cs_log(&[
            (
                "Base.cs",
                "using UnityEngine;\nclass Base : MonoBehaviour { }"
            ),
            ("Mid.cs", "class Mid : Base { }"),
            ("Leaf.cs", "class Leaf : Mid { void M() { print(\"x\"); } }"),
        ]),
        (1, 0)
    );
    // A same-named method of the class shadows the inherited helper.
    assert_eq!(
        mono(
            "using UnityEngine;\nclass A : MonoBehaviour { void print(string s) { } void M() { print(\"x\"); } }"
        ),
        (0, 0)
    );
    // Not a MonoBehaviour: a plain class with its own base.
    assert_eq!(
        mono("class A : IDisposable { void M() { print(\"x\"); } }"),
        (0, 0)
    );
    // A base the project cannot see may be a MonoBehaviour: undecidable, so reported.
    assert_eq!(
        mono("class A : NetworkBehaviour { void M() { print(\"x\"); } }"),
        (0, 1)
    );
}

// frob:ticket 01M64230Q2FSG2WXTFT4ENDA4R
// frob:tests crates/grimble-check/src/log/lang_csharp.rs::scan
#[test]
fn cs_log_native_import_output_functions_fire() {
    let one = |t: &str| cs_log(&[("A.cs", t)]);
    let pre = "using System.Runtime.InteropServices;\n";
    assert_eq!(
        one(&format!(
            "{pre}class N {{ [DllImport(\"libc\")] static extern int puts(string s); void M() {{ puts(\"x\"); }} }}"
        )),
        (1, 0)
    );
    assert_eq!(
        one(&format!(
            "{pre}class N {{ [DllImport(\"libc\", EntryPoint = \"write\")] static extern int sys_write(int fd, byte[] b, int n); void M() {{ sys_write(1, null, 0); }} }}"
        )),
        (1, 0)
    );
    assert_eq!(
        one(&format!(
            "{pre}class N {{ [DllImport(\"kernel32.dll\")] public static extern bool WriteConsole(int h); }}\nclass B {{ void M() {{ N.WriteConsole(1); }} }}"
        )),
        (1, 0)
    );
    assert_eq!(
        one(
            "class N { [System.Runtime.InteropServices.DllImport(\"libc\")] static extern int puts(string s); void M() { puts(\"x\"); } }"
        ),
        (1, 0)
    );
    // An unrelated native function is not output.
    assert_eq!(
        one(&format!(
            "{pre}class N {{ [DllImport(\"libc\")] static extern int getpid(); void M() {{ getpid(); }} }}"
        )),
        (0, 0)
    );
    // A computed EntryPoint cannot be resolved.
    assert_eq!(
        one(&format!(
            "{pre}class N {{ const string E = \"write\"; [DllImport(\"libc\", EntryPoint = E)] static extern int w(int fd); }}"
        )),
        (0, 1)
    );
}

/// Split a multi-file Python project's LOG001 results for `file` into (resolved, unresolved).
fn py_log(files: &[(&str, &str)], file: &str) -> (usize, usize) {
    let found: Vec<_> = direct(files)
        .into_iter()
        .filter(|f| f.file == file)
        .collect();
    let unres = found
        .iter()
        .filter(|f| matches!(f.severity, gob_rules::Severity::Unresolved))
        .count();
    (found.len() - unres, unres)
}

// frob:ticket 01M64230T88F77RTBYS9M3CY3C
// frob:tests crates/grimble-check/src/log/lang_python.rs::scan
// frob:tests crates/grimble-check/src/log/engine.rs::Project.exports_of
#[test]
fn py_log_star_import_from_project_module_resolves() {
    let util = ("util.py", "say = print\n_hidden = print\n");
    assert_eq!(
        py_log(
            &[util, ("app.py", "from util import *\nsay('x')\n")],
            "app.py"
        ),
        (1, 0)
    );
    assert_eq!(
        py_log(
            &[util, ("pkg/app.py", "from util import *\n_hidden('x')\n")],
            "pkg/app.py"
        ),
        (0, 0)
    );
    // an explicit local definition after the star import shadows it
    assert_eq!(
        py_log(
            &[
                util,
                ("app.py", "from util import *\ndef say(x): pass\nsay('x')\n")
            ],
            "app.py"
        ),
        (0, 0)
    );
    // a star import of a project module that exports nothing hostile stays clean
    assert_eq!(
        py_log(
            &[
                ("util.py", "x = 1\n"),
                ("app.py", "from util import *\nsay('x')\n")
            ],
            "app.py"
        )
        .1,
        0
    );
    // a relative star import resolves through the package path
    assert_eq!(
        py_log(
            &[
                ("pkg/util.py", "say = print\n"),
                ("pkg/app.py", "from .util import *\nsay('x')\n"),
            ],
            "pkg/app.py"
        ),
        (1, 0)
    );
}

// frob:ticket 01M65FKM97K956PQS8M509EQA2
// frob:tests crates/grimble-check/src/log/lang_python.rs::star_import
#[test]
fn py_log_star_import_binds_listed_name() {
    // only names listed in __all__ are bound
    let util = ("util.py", "say = print\nshout = print\n__all__ = ['say']\n");
    assert_eq!(
        py_log(
            &[util, ("app.py", "from util import *\nsay('x')\n")],
            "app.py"
        ),
        (1, 0)
    );
}

// frob:ticket 01M65FKM97K956PQS8M509EQA2
// frob:tests crates/grimble-check/src/log/lang_python.rs::star_import
#[test]
fn py_log_star_import_leaves_unlisted_name_unbound() {
    // an unlisted public alias stays unbound
    let util = ("util.py", "say = print\nshout = print\n__all__ = ['say']\n");
    assert_eq!(
        py_log(
            &[util, ("app.py", "from util import *\nshout('x')\n")],
            "app.py"
        ),
        (0, 0)
    );
}

// frob:ticket 01M65FKM97K956PQS8M509EQA2
// frob:tests crates/grimble-check/src/log/lang_python.rs::star_import
#[test]
fn py_log_star_import_exports_listed_underscore_name() {
    // an underscore name listed in __all__ is exported
    let util = ("util.py", "_quiet = print\n__all__ = ('_quiet',)\n");
    assert_eq!(
        py_log(
            &[util, ("app.py", "from util import *\n_quiet('x')\n")],
            "app.py"
        ),
        (1, 0)
    );
}

// frob:ticket 01M65FKM97K956PQS8M509EQA2
// frob:tests crates/grimble-check/src/log/lang_python.rs::star_import
#[test]
fn py_log_star_import_dunder_all_augmented_assign_extends() {
    // __all__ += extends the list
    let util = (
        "util.py",
        "a = print\nb = print\n__all__ = ['a']\n__all__ += ['b']\n",
    );
    assert_eq!(
        py_log(
            &[util, ("app.py", "from util import *\nb('x')\n")],
            "app.py"
        ),
        (1, 0)
    );
}

// frob:ticket 01M65FKM97K956PQS8M509EQA2
// frob:tests crates/grimble-check/src/log/lang_python.rs::star_import
#[test]
fn py_log_star_import_non_literal_dunder_all_binds_every_public_name() {
    // a non-literal __all__ falls back to every public name
    let util = ("util.py", "say = print\n__all__ = make()\n");
    assert_eq!(
        py_log(
            &[util, ("app.py", "from util import *\nsay('x')\n")],
            "app.py"
        ),
        (1, 0)
    );
}

// frob:ticket 01M64230T88F77RTBYS9M3CY3C
// frob:tests crates/grimble-check/src/log/engine.rs::Project
#[test]
fn py_log_long_reexport_chain_resolves_to_origin() {
    let chain = [
        ("a.py", "say = print\n"),
        ("b.py", "from a import say\n"),
        ("c.py", "from b import say as talk\n"),
        ("d.py", "from c import talk as shout\n"),
        ("e.py", "from d import shout as yell\n"),
        ("app.py", "from e import yell\nyell('x')\n"),
    ];
    assert_eq!(py_log(&chain, "app.py"), (1, 0));
    let mut star = chain.to_vec();
    star[2] = ("c.py", "from b import *\n");
    star[3] = ("d.py", "from c import *\n");
    star[4] = ("e.py", "from d import *\n");
    star[5] = ("app.py", "import e\ne.say('x')\n");
    assert_eq!(py_log(&star, "app.py"), (1, 0));
}

// frob:ticket 01M64230T88F77RTBYS9M3CY3C
// frob:tests crates/grimble-check/src/log/lang_python.rs::scan
// frob:tests crates/grimble-check/src/log/engine.rs::State.finish_nested
#[test]
fn py_log_exec_and_eval_of_constant_source_resolve() {
    let one = |t: &str| py_log(&[("a.py", t)], "a.py");
    assert_eq!(one("exec(\"print('x')\")\n"), (1, 0));
    assert_eq!(one("eval(\"print('x')\")\n"), (1, 0));
    assert_eq!(one("code = \"print('x')\"\nexec(code)\n"), (1, 0));
    assert_eq!(one("exec(\"pri\" \"nt('x')\")\n"), (1, 0));
    assert_eq!(
        one("exec(\"import sys\\nsys.stdout.write('x')\")\n"),
        (1, 0)
    );
    assert_eq!(one("exec(compile(\"print('x')\", 'f', 'exec'))\n"), (1, 0));
    assert_eq!(
        one("import builtins\nbuiltins.exec(\"print(1)\")\n"),
        (1, 0)
    );
    assert_eq!(one("exec(\"x = 1\")\n"), (0, 0));
    assert_eq!(one("exec(\"x = (\")\n"), (0, 1));
    // an unresolvable source is reported, never passed silently
    assert_eq!(one("exec(src)\n"), (0, 1));
    assert_eq!(one("def f(s):\n    eval(s)\n"), (0, 1));
    assert_eq!(one("exec(f\"print({1})\")\n"), (0, 1));
    assert_eq!(one("code = 'a'\ncode += 'b'\nexec(code)\n"), (0, 1));
    // a shadowing local named exec is not the builtin
    assert_eq!(one("def exec(s): pass\nexec(src)\n"), (0, 0));
}

// frob:ticket 01M6D5C4JDEMNSMNKBK62N4Y9Y
// frob:tests crates/grimble-check/src/log/lang_python.rs::explicit_namespace
#[test]
fn py_log_exec_globals_dict_replaces_the_caller_scope() {
    let one = |t: &str| py_log(&[("a.py", t)], "a.py");
    // the caller's `sys` alias does not leak into an explicit empty namespace
    assert_eq!(
        one("import sys\nexec(\"sys.stdout.write('x')\", {})\n"),
        (0, 0)
    );
    // a name the dict lists is bound to what its value denotes in the caller
    assert_eq!(
        one("import sys\nexec(\"sys.stdout.write('x')\", {\"sys\": sys})\n"),
        (1, 0)
    );
    assert_eq!(
        one("import sys\nexec(\"sys.stdout.write('x')\", globals={\"sys\": sys})\n"),
        (1, 0)
    );
    // a caller shadow of print does not reach a fresh namespace
    assert_eq!(
        one("def print(s): pass\nexec(\"print('x')\", {})\n"),
        (1, 0)
    );
    // any other mapping keeps the caller scope (over-approximation)
    assert_eq!(
        one("import sys\nexec(\"sys.stdout.write('x')\", globals())\n"),
        (1, 0)
    );
    assert_eq!(
        one("import sys\ng = {}\nexec(\"sys.stdout.write('x')\", g)\n"),
        (1, 0)
    );
}
