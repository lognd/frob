//! LOG001/LOG002 fixtures for the Java, C/C++ and Bash scanners.

// frob:ticket 01M63G1MW58WP8VBQ7T6NKDAMD

use gob_languages::Language;
use grimble_lints::pass::PathFile;

use super::pass::{LogOptions, analyze};

/// The (rule, anchor) pairs of the findings for one file.
fn run(path: &str, language: Language, text: &str) -> Vec<(String, String)> {
    let files = [PathFile {
        path,
        language,
        text,
    }];
    analyze(&files, &LogOptions::default())
        .findings
        .into_iter()
        .map(|f| (f.rule.to_owned(), f.anchor))
        .collect()
}

/// The LOG001 atom ids hit in `text`.
fn atoms(path: &str, language: Language, text: &str) -> Vec<String> {
    run(path, language, text)
        .into_iter()
        .filter(|(r, _)| r == "LOG001")
        .map(|(_, a)| a.split(':').nth(1).unwrap_or_default().to_owned())
        .collect()
}

fn java(text: &str) -> Vec<String> {
    atoms("A.java", Language::Java, text)
}

fn c(text: &str) -> Vec<String> {
    atoms("a.c", Language::C, text)
}

fn cpp(text: &str) -> Vec<String> {
    atoms("a.cpp", Language::Cpp, text)
}

fn sh(text: &str) -> Vec<String> {
    atoms("a.sh", Language::Shell, text)
}

// frob:tests crates/grimble-check/src/log/pass.rs::analyze
#[test]
fn java_system_out_and_err_are_direct_output() {
    let hits = java("class A { void f() { System.out.println(\"x\"); System.err.print(1); } }");
    assert_eq!(hits.len(), 2, "{hits:?}");
}

// frob:tests crates/grimble-check/src/log/pass.rs::analyze
#[test]
fn java_print_stack_trace_and_import_aliases() {
    assert_eq!(
        java("class A { void f(Exception e) { e.printStackTrace(); } }").len(),
        1
    );
    assert!(java("class A { void f(Exception e) { e.printStackTrace(log); } }").is_empty());
}

// frob:tests crates/grimble-check/src/log/pass.rs::analyze
#[test]
fn java_shadowing_strings_and_comments_are_clean() {
    assert!(java("class A { void f() { String s = \"System.out.println(1)\"; } }").is_empty());
    assert!(java("class A { /* System.out.println(1); */ }").is_empty());
    assert!(java("class A { void f(Object System) { System.out.println(1); } }").is_empty());
}

// frob:tests crates/grimble-check/src/log/pass.rs::analyze
#[test]
fn java_logging_import_satisfies_log002() {
    let with = run(
        "A.java",
        Language::Java,
        "import org.slf4j.Logger;\nclass A { Logger l; void f() { System.out.println(1); } }",
    );
    assert!(with.iter().all(|(r, _)| r != "LOG002"), "{with:?}");
    let without = run(
        "A.java",
        Language::Java,
        "class A { void f() { System.out.println(1); } }",
    );
    assert!(without.iter().any(|(r, _)| r == "LOG002"), "{without:?}");
}

// frob:tests crates/grimble-check/src/log/pass.rs::analyze
#[test]
fn c_stdio_calls_and_stream_arguments() {
    assert_eq!(c("int main(void){ printf(\"x\"); return 0; }").len(), 1);
    assert_eq!(
        c("void f(void){ fprintf(stderr, \"x\"); }"),
        ["c.stdio-stream"]
    );
    assert!(c("void f(FILE *out){ fprintf(out, \"x\"); }").is_empty());
    assert_eq!(c("void f(void){ perror(\"x\"); }"), ["c.stderr-helpers"]);
}

// frob:tests crates/grimble-check/src/log/pass.rs::analyze
#[test]
fn c_fd_writes_macros_shadowing_and_noise() {
    assert_eq!(c("void f(void){ write(2, \"x\", 1); }"), ["c.fd-write"]);
    // A non-constant fd cannot be decided statically, so it is reported unresolved.
    assert_eq!(c("void f(int fd){ write(fd, \"x\", 1); }"), ["universal"]);
    assert_eq!(
        c("#define LOG(m) fprintf(stderr, \"%s\", m)\n"),
        ["c.stdio-stream"]
    );
    assert!(c("void printf(const char*s){}\nvoid f(void){ printf(\"x\"); }").is_empty());
    assert!(c("/* printf(\"x\"); */ const char *s = \"printf(1)\";").is_empty());
}

// frob:tests crates/grimble-check/src/log/pass.rs::analyze
#[test]
fn cpp_streams_and_using_declarations() {
    assert_eq!(
        cpp("#include <iostream>\nvoid f(){ std::cout << 1 << 2; }"),
        ["c.cpp-streams"]
    );
    assert_eq!(
        cpp("using namespace std;\nvoid f(){ cerr << 1; }"),
        ["c.cpp-streams"]
    );
    assert_eq!(
        cpp("using std::clog;\nvoid f(){ clog << 1; }"),
        ["c.cpp-streams"]
    );
    assert!(cpp("void f(std::ostream& cout){ cout << 1; }").is_empty());
}

// frob:tests crates/grimble-check/src/log/pass.rs::analyze
#[test]
fn c_logging_include_satisfies_log002() {
    let with = run(
        "a.cpp",
        Language::Cpp,
        "#include <spdlog/spdlog.h>\nvoid f(){ std::cout << 1; }",
    );
    assert!(with.iter().all(|(r, _)| r != "LOG002"), "{with:?}");
}

// frob:tests crates/grimble-check/src/log/pass.rs::analyze
#[test]
fn bash_echo_printf_and_redirects() {
    assert_eq!(sh("echo hi\n"), ["sh.echo"]);
    assert_eq!(sh("printf '%s' hi\n"), ["sh.printf"]);
    assert!(sh("printf -v x '%s' hi\n").is_empty());
    assert_eq!(sh("echo hi >&2\n"), ["sh.stderr-redirect"]);
    assert_eq!(sh("echo hi > /dev/stderr\n"), ["sh.stderr-redirect"]);
    assert_eq!(sh("foo 2>&1\n"), ["sh.stderr-redirect"]);
    assert_eq!(sh("echo hi >/dev/fd/2\n"), ["sh.fd-write"]);
}

// frob:tests crates/grimble-check/src/log/pass.rs::analyze
#[test]
fn bash_command_builtin_backslash_and_quoted_names_still_echo() {
    assert_eq!(sh("command echo hi\n"), ["sh.echo"]);
    assert_eq!(sh("builtin echo hi\n"), ["sh.echo"]);
    assert_eq!(sh("command -p printf '%s' hi\n"), ["sh.printf"]);
    assert_eq!(sh("\\echo hi\n"), ["sh.echo"]);
    assert_eq!(sh("'echo' hi\n"), ["sh.echo"]);
    assert_eq!(sh("\"echo\" hi\n"), ["sh.echo"]);
}

// frob:tests crates/grimble-check/src/log/pass.rs::analyze
#[test]
fn bash_command_query_and_captured_evasions_stay_clean() {
    assert!(sh("command -v echo\n").is_empty());
    assert!(sh("x=$(command echo hi)\n").is_empty());
    assert!(sh("\\echo hi > out.txt\n").is_empty());
    assert!(sh("echo() { :; }\n'echo' hi\n").is_empty());
}

// frob:tests crates/grimble-check/src/log/pass.rs::analyze
#[test]
fn bash_captured_and_redirected_output_is_clean() {
    assert!(sh("x=$(echo hi)\n").is_empty());
    assert!(sh("echo hi | grep h\n").is_empty());
    assert!(sh("echo hi > out.txt\n").is_empty());
    assert!(sh("foo >/dev/null 2>&1\n").is_empty());
    assert!(sh("# echo hi\nx='echo hi'\n").is_empty());
}

// frob:tests crates/grimble-check/src/log/pass.rs::analyze
#[test]
fn bash_logger_is_sanctioned_and_functions_shadow_or_wrap() {
    let out = run("a.sh", Language::Shell, "logger -t x hi\necho hi\n");
    assert!(out.iter().all(|(r, _)| r != "LOG002"), "{out:?}");
    assert!(sh("echo() { :; }\necho hi\n").is_empty());
    let wrapped = sh("die() { echo \"$1\" >&2; }\ndie boom\n");
    assert!(wrapped.contains(&"sh.die".to_owned()), "{wrapped:?}");
}

// frob:ticket 01M6SGZYFK85YEPA1TVKGBAD9H
// frob:tests crates/grimble-check/src/log/catalogue.rs::Atom
#[test]
fn python_stream_sinks_fire_only_for_a_std_stream_destination() {
    let py = |t: &str| atoms("a.py", Language::Python, t);
    assert_eq!(
        py("import json, sys\njson.dump({}, sys.stdout)\n"),
        ["py.json-dump"]
    );
    assert_eq!(
        py("import json, sys\nout = sys.stderr\njson.dump({}, out)\n"),
        ["py.json-dump"]
    );
    assert_eq!(
        py("import shutil, sys\nshutil.copyfileobj(src, sys.stdout)\n"),
        ["py.shutil"]
    );
    assert_eq!(
        py("import csv, sys\nw = csv.writer(sys.stdout)\n"),
        ["py.csv-writer"]
    );
    assert!(py("import json\njson.dump({}, fh)\n").is_empty());
    assert!(py("import csv\nw = csv.writer(fh)\n").is_empty());
}

/// The number of unresolved LOG001 reports for `text`.
fn unresolved(path: &str, language: Language, text: &str) -> usize {
    run(path, language, text)
        .into_iter()
        .filter(|(r, a)| r == "LOG001" && a.contains(":dynamic:"))
        .count()
}

// frob:tests crates/grimble-check/src/log/catalogue.rs::Group.mode_unresolved
#[test]
fn open_with_a_non_constant_mode_is_unresolved_not_guessed() {
    let py = |t: &str| unresolved("a.py", Language::Python, t);
    assert_eq!(py("def f(p, m):\n    open(p, m)\n"), 1);
    assert_eq!(py("def f(p, m):\n    open(p, mode=m)\n"), 1);
    assert_eq!(py("m = 'r'\nopen('x', m)\n"), 0);
    assert_eq!(py("open('x')\nopen('x', 'r')\n"), 0);
}

// frob:tests crates/grimble-check/src/log/catalogue.rs::Group.mode_unresolved
#[test]
fn js_open_sync_with_a_non_constant_mode_is_unresolved() {
    let js = |t: &str| unresolved("a.js", Language::JavaScript, t);
    assert_eq!(
        js("const fs = require('fs');\nfunction f(p, m) { fs.openSync(p, m); }"),
        1
    );
    assert_eq!(js("const fs = require('fs');\nfs.openSync('p', 'r');"), 0);
}

// frob:tests crates/grimble-check/src/log/lang_js.rs::then_callback
#[test]
fn js_import_then_callback_parameter_is_the_module() {
    let js = |t: &str| unresolved("a.js", Language::JavaScript, t);
    assert_eq!(
        js("function f(p, m) { import('fs').then(fs => fs.openSync(p, m)); }"),
        1
    );
    assert_eq!(
        js("function f(p, m) { import('fs').then(function (fs) { fs.openSync(p, m); }); }"),
        1
    );
    assert_eq!(
        js("function f(p, m) { import('fs').then(({ openSync }) => openSync(p, m)); }"),
        1
    );
    assert_eq!(
        js("function f(p, m) { require('fs').then(fs => fs.openSync(p, m)); }"),
        1
    );
    // A callback on something that is not an import leaves its parameter a plain local.
    assert_eq!(
        js("function f(p, m) { load('fs').then(fs => fs.openSync(p, m)); }"),
        0
    );
    assert_eq!(
        js("function f(p) { import('fs').then(fs => fs.openSync(p, 'r')); }"),
        0
    );
}

// frob:tests crates/grimble-check/src/log/pass.rs::analyze
#[test]
fn js_dynamic_console_member_is_unresolved() {
    let js = |t: &str| unresolved("a.js", Language::JavaScript, t);
    assert_eq!(js("function f(name) { console[name]('x'); }"), 1);
    assert_eq!(js("console['log']('x');"), 0);
}

// frob:tests crates/grimble-check/src/log/pass.rs::analyze
#[test]
fn bash_dynamic_descriptor_redirect_is_unresolved() {
    let sh = |t: &str| unresolved("a.sh", Language::Shell, t);
    assert_eq!(sh("echo hi >&$fd\n"), 1);
    assert_eq!(sh("echo hi > /dev/fd/$n\n"), 1);
    assert_eq!(sh("echo hi >&2\n"), 0);
    assert_eq!(sh("echo hi > \"$file\"\n"), 0);
}

// frob:tests crates/grimble-check/src/log/pass.rs::analyze
#[test]
fn rust_macro_rules_body_is_scanned_and_extern_c_is_an_atom() {
    let rs = |t: &str| atoms("a.rs", Language::Rust, t);
    let m = rs("macro_rules! say { ($x:expr) => { println!(\"{}\", $x) }; }");
    assert_eq!(m.len(), 1, "{m:?}");
    assert!(rs("macro_rules! say { ($x:expr) => { $x }; }").is_empty());
    let e = rs("extern \"C\" { fn puts(s: *const u8) -> i32; }");
    assert_eq!(e, ["rust.extern-c"], "{e:?}");
}

fn zig(text: &str) -> Vec<String> {
    atoms("a.zig", Language::Zig, text)
}

fn cuda(text: &str) -> Vec<String> {
    atoms("a.cu", Language::Cuda, text)
}

// frob:tests crates/grimble-check/src/log/pass.rs::analyze
// frob:tests crates/grimble-check/src/log/engine.rs::name_field
#[test]
fn zig_debug_print_is_direct_output() {
    let hits =
        zig("const std = @import(\"std\");\npub fn main() void { std.debug.print(\"x\", .{}); }\n");
    assert_eq!(hits, vec!["zig.debug-print".to_owned()], "{hits:?}");
}

// frob:tests crates/grimble-check/src/log/pass.rs::analyze
#[test]
fn zig_const_alias_of_print_resolves() {
    let hits = zig(
        "const std = @import(\"std\");\nconst print = std.debug.print;\npub fn main() void { print(\"x\", .{}); }\n",
    );
    assert_eq!(hits, vec!["zig.debug-print".to_owned()], "{hits:?}");
}

// frob:tests crates/grimble-check/src/log/pass.rs::analyze
#[test]
fn zig_stdout_writer_chain_is_one_hit() {
    let hits = zig(
        "const std = @import(\"std\");\npub fn main() !void { try std.io.getStdOut().writer().print(\"x\", .{}); }\n",
    );
    assert_eq!(hits.len(), 1, "{hits:?}");
}

// frob:tests crates/grimble-check/src/log/pass.rs::analyze
#[test]
fn zig_posix_write_needs_a_std_fd() {
    let src = "const std = @import(\"std\");\npub fn main() !void { _ = try std.posix.write(FD, \"x\"); }\n";
    assert_eq!(zig(&src.replace("FD", "2")).len(), 1);
    assert!(zig(&src.replace("FD", "fd")).is_empty());
}

// frob:tests crates/grimble-check/src/log/pass.rs::analyze
#[test]
fn zig_shadowing_strings_and_comments_are_clean() {
    assert!(zig("pub fn main() void { const s = \"std.debug.print\"; _ = s; }\n").is_empty());
    assert!(zig("// std.debug.print(\"x\", .{});\npub fn main() void {}\n").is_empty());
    assert!(zig("const std = @import(\"std\");\nfn f(std: anytype) void { std.debug.print(\"x\", .{}); }\n").is_empty());
}

// frob:tests crates/grimble-check/src/log/pass.rs::analyze
#[test]
fn zig_std_log_is_not_output() {
    assert!(
        zig("const std = @import(\"std\");\npub fn main() void { std.log.info(\"x\", .{}); }\n")
            .is_empty()
    );
}

// frob:tests crates/grimble-check/src/log/pass.rs::analyze
#[test]
fn cuda_host_printf_is_direct_output() {
    let hits = cuda("void f() { printf(\"x\"); }\n");
    assert_eq!(hits, vec!["c.stdio-out".to_owned()], "{hits:?}");
}

// frob:tests crates/grimble-check/src/log/pass.rs::analyze
#[test]
fn cuda_kernel_parses_and_scans_clean() {
    assert!(cuda("__global__ void k(int *p) { p[0] = 1; }\n").is_empty());
}

// frob:ticket 01M6SGZYFK85YEPA1TVKGBAD9H
// frob:tests crates/grimble-check/src/log/lang_python.rs::receiver_ctor_hit
#[test]
fn python_chained_path_write_to_a_std_stream_path_is_reported() {
    let py = |t: &str| atoms("a.py", Language::Python, t);
    assert_eq!(
        py("from pathlib import Path\nPath('/dev/stderr').write_text('x')\n"),
        ["py.path-std"]
    );
    assert_eq!(
        py("import pathlib\npathlib.Path('/dev/stdout').open('w').write('x')\n"),
        ["py.path-std"]
    );
    assert!(py("from pathlib import Path\nPath('x.log').write_text('x')\n").is_empty());
    assert!(py("import os\nos.open('x.log', os.O_WRONLY)\n").is_empty());
}

// frob:ticket 01M6SGZYFK85YEPA1TVKGBAD9H
// frob:tests crates/grimble-check/src/log/lang_js.rs::local_pipe_to_std
#[test]
fn js_pipe_from_a_local_stream_into_a_std_stream_is_reported() {
    let js = |t: &str| atoms("a.js", Language::JavaScript, t);
    assert_eq!(js("src.pipe(process.stdout);"), ["js.pipe"]);
    assert_eq!(
        js("const out = process.stderr; a.pipe(b).pipe(out);"),
        ["js.pipe"]
    );
    assert!(js("src.pipe(local);").is_empty());
    assert!(js("src.pipe(fs.createWriteStream('a'));").is_empty());
}

// frob:ticket 01M6SGZYFK85YEPA1TVKGBAD9H
// frob:tests crates/grimble-check/src/log/lang_rust.rs::locked_std_handle
#[test]
fn rust_written_lock_handle_is_reported_but_a_query_is_not() {
    let rs = |t: &str| atoms("a.rs", Language::Rust, t);
    assert_eq!(
        rs(
            "use std::io::Write; fn f() { let mut o = std::io::stdout().lock(); writeln!(o, \"x\").ok(); }"
        ),
        ["rust.io-stdout"]
    );
    assert_eq!(
        rs(
            "use std::io::Write; fn f() { let mut o = std::io::stderr().lock(); o.write_all(b\"x\").ok(); }"
        ),
        ["rust.io-stderr"]
    );
    assert!(rs("fn f() { let o = std::io::stdout().lock(); }").is_empty());
}

// frob:ticket 01M7DZCFW0YB0PH3WDFWR5Q961
// frob:tests crates/grimble-check/src/log/catalogue.rs::conditions_hold
#[test]
fn python_open_on_a_std_fd_is_reported_and_file_opens_are_not() {
    let py = |t: &str| atoms("a.py", Language::Python, t);
    assert_eq!(py("open(1, 'w').write('x')\n"), ["py.open-fd"]);
    assert_eq!(py("f = open(2, 'w')\n"), ["py.open-fd"]);
    assert_eq!(
        py("import sys\nopen(sys.stdout.fileno(), 'w').write('x')\n"),
        ["py.open-fd"]
    );
    assert_eq!(py("open(file=1, mode='w')\n"), ["py.open-fd"]);
    assert!(py("open('x.txt', 'w', 1)\n").is_empty());
    assert!(py("open(1)\n").is_empty());
    assert!(py("open('x.txt', 'w')\n").is_empty());
}

// frob:ticket 01M7DZCFW0YB0PH3WDFWR5Q961
// frob:tests crates/grimble-check/src/log/catalogue.rs::conditions_hold
#[test]
fn python_file_handle_destinations_are_advisory_and_std_ones_report() {
    let py = |t: &str| atoms("a.py", Language::Python, t);
    assert!(py("import json\nwith open('d.json', 'w') as f:\n    json.dump({}, f)\n").is_empty());
    assert_eq!(
        py("import json, sys\njson.dump({}, sys.stdout)\n"),
        ["py.json-dump"]
    );
}

// frob:ticket 01M906T8SDXGGSWHCCJH0FTE3D
// frob:tests crates/grimble-check/src/log/lang_rust.rs::resolve_parts
#[test]
fn rust_a_local_value_does_not_shadow_a_macro_or_a_path_head() {
    let rs = |t: &str| atoms("a.rs", Language::Rust, t);
    assert_eq!(
        rs("fn f() { let print = 1; print!(\"{}\", print); }"),
        ["rust.print"]
    );
    assert_eq!(
        rs("fn std() {} fn f() { std::println!(\"x\"); }"),
        ["rust.println"]
    );
    assert!(rs("macro_rules! print { () => {}; } fn f() { print!(); }").is_empty());
}

// frob:ticket 01M906T8SDXGGSWHCCJH0FTE3D
// frob:tests crates/grimble-check/src/log/lang_rust.rs::is_query_use
#[test]
fn rust_a_stored_handle_locked_for_writing_keeps_its_obtain_reported() {
    let rs = |t: &str| atoms("a.rs", Language::Rust, t);
    assert_eq!(
        rs(
            "use std::io::Write; fn f() { let o = std::io::stdout(); let mut l = o.lock(); writeln!(l, \"x\").ok(); }"
        ),
        ["rust.io-stdout"]
    );
    assert_eq!(
        rs(
            "use std::io::Write; fn f() { let o = std::io::stderr(); o.lock().write_all(b\"x\").ok(); }"
        ),
        ["rust.io-stderr"]
    );
}

// frob:ticket 01M906T8SDXGGSWHCCJH0FTE3D
// frob:tests crates/grimble-check/src/log/lang_python.rs::visit
#[test]
fn python_a_method_name_does_not_shadow_the_builtin_inside_its_own_body() {
    let py = |t: &str| atoms("a.py", Language::Python, t);
    assert_eq!(
        py("class C:\n    def print(self, m):\n        print(m)\n"),
        ["py.print"]
    );
    assert!(py("def print(m):\n    pass\nprint(1)\n").is_empty());
}

/// A class named `name` whose only base is the type named `base`.
fn class_over(name: &str, base: &str) -> super::lang_csharp::ClassDecl {
    super::lang_csharp::ClassDecl {
        name: name.to_owned(),
        own_print: false,
        bases: vec![vec![base.to_owned()]],
    }
}

// frob:ticket 01M906T8SDXGGSWHCCJH0FTE3D
// frob:tests crates/grimble-check/src/log/lang_csharp.rs::seed
#[test]
fn csharp_a_long_inheritance_chain_listed_in_reverse_is_closed_over_monobehaviour() {
    let mut project = super::engine::Project::default();
    let mut classes: Vec<_> = (0..300)
        .map(|i| class_over(&format!("C{}", i + 1), &format!("C{i}")))
        .collect();
    classes.reverse();
    classes.push(super::lang_csharp::ClassDecl {
        name: "C0".to_owned(),
        own_print: false,
        bases: vec![vec!["UnityEngine".to_owned(), "MonoBehaviour".to_owned()]],
    });
    let decls = super::lang_csharp::Decls {
        classes,
        externs: Vec::new(),
    };
    super::lang_csharp::seed(&mut project, &[decls]);
    assert_eq!(project.mono.len(), 301);
    assert!(project.mono.contains("C300") && project.mono.contains("C0"));
    assert!(project.open_bases.is_empty());
}

// frob:ticket 01M906T8SDXGGSWHCCJH0FTE3D
// frob:tests crates/grimble-check/src/log/lang_csharp.rs::seed
#[test]
fn csharp_a_class_over_an_unseen_base_opens_its_descendants() {
    let mut project = super::engine::Project::default();
    let decls = super::lang_csharp::Decls {
        classes: vec![
            class_over("Leaf", "Mid"),
            class_over("Mid", "Root"),
            class_over("Root", "ThirdPartyBase"),
        ],
        externs: Vec::new(),
    };
    super::lang_csharp::seed(&mut project, &[decls]);
    let open: Vec<&str> = project.open_bases.iter().map(String::as_str).collect();
    assert_eq!(open, ["Leaf", "Mid", "Root"]);
    assert!(project.mono.is_empty());
}

// frob:ticket 01M906T8SDXGGSWHCCJH0FTE3D
// frob:tests crates/grimble-check/src/log/lang_c.rs::using
#[test]
fn cpp_a_using_declaration_list_binds_every_name() {
    assert_eq!(
        cpp("using std::cout, std::cerr;\nvoid f(){ cerr << 1; }"),
        ["c.cpp-streams"]
    );
    assert_eq!(
        cpp("using std::cout, std::cerr;\nvoid f(){ cout << 1; }"),
        ["c.cpp-streams"]
    );
}

/// How many findings of `text` are the too-deep report.
fn too_deep_count(path: &str, language: Language, text: &str) -> usize {
    run(path, language, text)
        .into_iter()
        .filter(|(_, a)| a.ends_with(":too-deep"))
        .count()
}

// frob:ticket 01M9124M6WX9MA4SGW3GNQHW1X
// frob:tests crates/grimble-check/src/log/pass.rs::analyze
// frob:tests crates/grimble-check/src/log/engine.rs::too_deep
#[test]
fn a_very_long_python_member_chain_is_unresolved_not_a_stack_overflow() {
    let py = format!(
        "a{}
",
        ".b".repeat(5000)
    );
    assert_eq!(too_deep_count("a.py", Language::Python, &py), 1);
}

// frob:ticket 01M9124M6WX9MA4SGW3GNQHW1X
// frob:tests crates/grimble-check/src/log/pass.rs::analyze
// frob:tests crates/grimble-check/src/log/engine.rs::too_deep
#[test]
fn a_very_long_javascript_member_chain_is_unresolved_not_a_stack_overflow() {
    let js = format!(
        "a{};
",
        ".b".repeat(5000)
    );
    assert_eq!(too_deep_count("a.js", Language::JavaScript, &js), 1);
}

// frob:ticket 01M9124M6WX9MA4SGW3GNQHW1X
// frob:tests crates/grimble-check/src/log/pass.rs::analyze
#[test]
fn a_python_member_chain_within_the_depth_bound_is_still_scanned() {
    let py = format!(
        "import sys
sys{}.stdout.write('x')
",
        ".b".repeat(50)
    );
    assert_eq!(too_deep_count("a.py", Language::Python, &py), 0);
}

// frob:ticket 01M9124M6WX9MA4SGW3GNQHW1X
// frob:tests crates/grimble-check/src/log/pass.rs::analyze
#[test]
fn a_javascript_member_chain_within_the_depth_bound_is_still_scanned() {
    let js = format!(
        "console.log('x'){};
",
        ".b".repeat(50)
    );
    assert_eq!(atoms("a.js", Language::JavaScript, &js).len(), 1);
}

// frob:ticket 01M9124MKDT2YVSMZ11NC8YGJ6
// frob:tests crates/grimble-check/src/log/pass.rs::analyze
#[test]
fn a_rust_block_of_many_lets_is_scanned_and_each_handle_is_judged_on_its_own_uses() {
    let lets = "    let v = 1;
"
    .repeat(300);
    let mut body = format!(
        "use std::io::{{Write, IsTerminal}};
fn f() {{
{lets}"
    );
    body.push_str("    let q = std::io::stdout();\n    let _t = q.is_terminal();\n");
    body.push_str("    let w = std::io::stdout().lock();\n    writeln!(w, \"x\").ok();\n}\n");
    let hits = atoms("a.rs", Language::Rust, &body);
    assert_eq!(hits, ["rust.io-stdout"], "{hits:?}");
}

// frob:ticket 01M9124N08SQ64ZYKJS0SWB849
// frob:tests crates/grimble-check/src/log/pass.rs::analyze
#[test]
fn exec_source_sees_the_caller_scope_and_leaves_no_binding_behind() {
    let py = |t: &str| atoms("a.py", Language::Python, t);
    assert_eq!(py("import sys\nexec(\"sys.stdout.write('x')\")\n").len(), 1);
    assert!(py("exec(\"p = print\")\np('x')\n").is_empty());
    assert_eq!(py("exec(\"p = print\")\nprint('x')\n").len(), 1);
    let many = "import sys\n".to_owned() + &"exec(\"sys.stdout.write('x')\")\n".repeat(200);
    assert_eq!(py(&many).len(), 200);
}

// frob:ticket 01M9124NCWDT0SQGXNZJHGCMF0
// frob:tests crates/grimble-check/src/log/pass.rs::analyze
#[test]
fn bash_printf_dash_v_is_only_the_first_operand_and_redirect_words_follow_the_shell() {
    assert!(sh("printf -vx '%s' hi\n").is_empty());
    assert!(sh("command printf -v x '%s' hi\n").is_empty());
    assert_eq!(sh("printf '%s\n' -v\n"), ["sh.printf"]);
    assert_eq!(sh("printf -- -v\n"), ["sh.printf"]);
    assert_eq!(sh("echo hi >&/dev/stderr\n"), ["sh.stderr-redirect"]);
    assert_eq!(sh("echo hi >&2-\n"), ["sh.stderr-redirect"]);
    assert!(sh("echo hi >&-\n").is_empty());
    assert!(sh("echo hi >&out.txt\n").is_empty());
}

// frob:ticket 01M92B4B15NQSQMHXJG8PPGWCD
// frob:tests crates/grimble-check/src/log/lang_bash.rs::scan_script
#[test]
fn bash_eval_and_shell_dash_c_literals_are_followed() {
    assert_eq!(sh("eval 'echo hi'\n"), ["sh.echo"]);
    assert_eq!(sh("eval echo hi\n"), ["sh.echo"]);
    assert_eq!(sh("eval \"echo 'hi there'\"\n"), ["sh.echo"]);
    assert_eq!(sh("bash -c 'echo hi'\n"), ["sh.echo"]);
    assert_eq!(sh("sh -ec \"printf '%s' hi\"\n"), ["sh.printf"]);
    assert_eq!(sh("bash -o pipefail -c 'echo hi' name arg\n"), ["sh.echo"]);
    assert_eq!(sh("exec bash -c 'echo hi'\n"), ["sh.echo"]);
    assert_eq!(sh("command eval 'echo hi'\n"), ["sh.echo"]);
    assert_eq!(sh("eval eval echo hi\n"), ["sh.echo"]);
}

// frob:ticket 01M92B4B15NQSQMHXJG8PPGWCD
// frob:tests crates/grimble-check/src/log/lang_bash.rs::scan_script
#[test]
fn bash_followed_scripts_keep_the_capture_and_redirect_rules() {
    assert!(sh("x=$(eval 'echo hi')\n").is_empty());
    assert!(sh("bash -c 'echo hi' > out.txt\n").is_empty());
    assert!(sh("bash -c 'echo hi | grep h'\n").is_empty());
    assert_eq!(sh("bash -c 'echo hi >&2'\n"), ["sh.stderr-redirect"]);
}

// frob:ticket 01M92B4B15NQSQMHXJG8PPGWCD
// frob:tests crates/grimble-check/src/log/bash_eval.rs::target
#[test]
fn bash_dash_c_without_a_script_and_script_files_are_not_followed() {
    assert!(sh("bash script.sh\n").is_empty());
    assert!(sh("bash \"$script\"\n").is_empty());
    assert!(sh("bash -x script.sh 'echo hi'\n").is_empty());
    assert!(sh("eval\n").is_empty());
    assert!(sh("echo() { :; }\neval 'echo hi'\n").is_empty());
    assert!(sh("command -v eval\n").is_empty());
}

// frob:ticket 01M92B4B15NQSQMHXJG8PPGWCD
// frob:tests crates/grimble-check/src/log/bash_eval.rs::target
#[test]
fn bash_eval_and_dash_c_built_at_run_time_are_unresolved() {
    let sh = |t: &str| unresolved("a.sh", Language::Shell, t);
    assert_eq!(sh("eval \"echo $x\"\n"), 1);
    assert_eq!(sh("eval \"$cmd\"\n"), 1);
    assert_eq!(sh("eval echo *.txt\n"), 1);
    assert_eq!(sh("bash -c \"$cmd\"\n"), 1);
    assert_eq!(sh("sh -c \"echo $x\"\n"), 1);
    assert_eq!(sh("eval 'echo hi'\n"), 0);
}

// frob:ticket 01M92B4B15NQSQMHXJG8PPGWCD
// frob:tests crates/grimble-check/src/log/lang_bash.rs::scan_script
#[test]
fn bash_eval_of_a_script_that_does_not_parse_is_unresolved() {
    let sh = |t: &str| unresolved("a.sh", Language::Shell, t);
    assert_eq!(sh("eval 'if then((('\n"), 1);
}

// frob:ticket 01M92B4B15NQSQMHXJG8PPGWCD
// frob:tests crates/grimble-check/src/log/lang_bash.rs::scan_script
#[test]
fn bash_eval_nesting_is_followed_to_a_bound_then_unresolved() {
    let deep = format!("{}echo hi\n", "eval ".repeat(8));
    assert_eq!(unresolved("a.sh", Language::Shell, &deep), 1);
    assert!(!sh(&deep).contains(&"sh.echo".to_owned()));
}

// frob:ticket 01M92B4BCFYRFHDE5D5KYX3RD6
// frob:tests crates/grimble-check/src/log/pass.rs::analyze
#[test]
fn an_unparsable_file_is_reported_unresolved_naming_it() {
    let huge = "#".repeat(3 * 1024 * 1024);
    let out = run("big.sh", Language::Shell, &huge);
    assert_eq!(
        out,
        [("LOG001".to_owned(), "big.sh:unscannable:LOG001".to_owned())]
    );
}

// frob:ticket 01M92MMKRYSXCYA9A84SBEV35N
// frob:tests crates/grimble-check/src/log/bash_eval.rs::target
#[test]
fn bash_wrappers_env_sudo_xargs_and_su_dash_c_are_followed() {
    assert_eq!(sh("env bash -c 'echo hi'\n"), ["sh.echo"]);
    assert_eq!(sh("env -i FOO=bar sh -c 'echo hi'\n"), ["sh.echo"]);
    assert_eq!(
        sh("env -u HOME FOO=\"$x\" bash -c 'echo hi'\n"),
        ["sh.echo"]
    );
    assert_eq!(sh("sudo bash -c 'echo hi'\n"), ["sh.echo"]);
    assert_eq!(sh("sudo -u root -E sh -c 'echo hi'\n"), ["sh.echo"]);
    assert_eq!(sh("sudo -nu root sh -c 'echo hi'\n"), ["sh.echo"]);
    assert_eq!(sh("sudo env A=1 bash -c 'echo hi'\n"), ["sh.echo"]);
    assert_eq!(
        sh("/usr/bin/sudo --user root bash -c 'echo hi'\n"),
        ["sh.echo"]
    );
    assert_eq!(sh("sudo -- bash -c 'echo hi'\n"), ["sh.echo"]);
    assert_eq!(sh("xargs -n 1 sh -c 'echo hi'\n"), ["sh.echo"]);
    assert_eq!(sh("xargs -I{} bash -c 'echo hi' _ {}\n"), ["sh.echo"]);
    assert_eq!(sh("su -c 'echo hi'\n"), ["sh.echo"]);
    assert_eq!(sh("su - root -c 'echo hi'\n"), ["sh.echo"]);
    assert_eq!(sh("su -s /bin/sh root -c 'echo hi'\n"), ["sh.echo"]);
}

// frob:ticket 01M92MMKRYSXCYA9A84SBEV35N
// frob:tests crates/grimble-check/src/log/bash_eval.rs::target
#[test]
fn bash_wrapped_dash_c_built_at_run_time_is_unresolved() {
    let sh = |t: &str| unresolved("a.sh", Language::Shell, t);
    assert_eq!(sh("sudo bash -c \"$cmd\"\n"), 1);
    assert_eq!(sh("env X=1 sh -c \"echo $x\"\n"), 1);
    assert_eq!(sh("xargs sh -c \"$cmd\"\n"), 1);
    assert_eq!(sh("su -c \"$cmd\"\n"), 1);
    assert_eq!(sh("bash $opts -c 'echo hi'\n"), 1);
    assert_eq!(sh("sudo bash \"$flag\" -c 'echo hi'\n"), 1);
    assert_eq!(sh("sudo bash -c 'echo hi'\n"), 0);
}

// frob:ticket 01M92MMKRYSXCYA9A84SBEV35N
// frob:tests crates/grimble-check/src/log/bash_eval.rs::target
#[test]
fn bash_wrappers_that_run_no_script_are_not_followed() {
    assert!(sh("sudo bash script.sh\n").is_empty());
    assert!(sh("env\n").is_empty());
    assert!(sh("env FOO=bar\n").is_empty());
    assert!(sh("xargs\n").is_empty());
    assert!(sh("su root\n").is_empty());
    assert!(sh("sudo bash \"$script\"\n").is_empty());
}

// frob:ticket 01M936GAPZJ3JQATPE7JT31R4T
// frob:tests crates/grimble-check/src/log/bash_eval.rs::split_target
#[test]
fn bash_env_dash_s_split_string_is_followed_to_the_shell_it_runs() {
    assert_eq!(sh("env -S 'bash -c' 'echo hi'\n"), ["sh.echo"]);
    assert_eq!(sh("env -i -S'sh -c' 'echo hi'\n"), ["sh.echo"]);
    assert_eq!(sh("env --split-string='bash -c' 'echo hi'\n"), ["sh.echo"]);
    assert_eq!(sh("sudo env -S 'bash -c' 'echo hi'\n"), ["sh.echo"]);
}

// frob:ticket 01M936GAPZJ3JQATPE7JT31R4T
// frob:tests crates/grimble-check/src/log/bash_eval.rs::split_target
#[test]
fn bash_env_dash_s_that_runs_no_script_is_not_followed() {
    assert!(sh("env -S 'echo hi'\n").is_empty());
    assert!(sh("env -S 'bash script.sh'\n").is_empty());
    assert!(sh("env -S 'FOO=1'\n").is_empty());
    assert!(sh("env -u X FOO=1 bash -c 'echo hi' | cat\n").is_empty());
}

// frob:ticket 01M936GAPZJ3JQATPE7JT31R4T
// frob:tests crates/grimble-check/src/log/bash_eval.rs::split_script
#[test]
fn bash_env_dash_s_that_cannot_be_split_is_unresolved() {
    let sh = |t: &str| unresolved("a.sh", Language::Shell, t);
    assert_eq!(sh("env -S \"$str\" 'echo hi'\n"), 1);
    assert_eq!(sh("env -S 'bash -c \"echo hi\"'\n"), 1);
    assert_eq!(sh("env -S \"bash -c $x\"\n"), 1);
    assert_eq!(sh("env -S 'bash -c; id' 'echo hi'\n"), 1);
}

// frob:ticket 01M936GAPZJ3JQATPE7JT31R4T
// frob:tests crates/grimble-check/src/log/bash_eval.rs::split_script
#[test]
fn bash_env_dash_s_that_splits_cleanly_is_not_unresolved() {
    let sh = |t: &str| unresolved("a.sh", Language::Shell, t);
    assert_eq!(sh("env -S 'bash -c' 'echo hi'\n"), 0);
    assert_eq!(sh("env -S 'echo hi'\n"), 0);
}

// frob:ticket 01M936GB3GGY4FHPHYF48GG84N
// frob:tests crates/grimble-check/src/log/bash_eval.rs::peel
#[test]
fn bash_dynamic_command_word_behind_a_wrapper_is_unresolved() {
    let sh = |t: &str| unresolved("a.sh", Language::Shell, t);
    assert_eq!(sh("sudo \"$sh\" -c 'echo hi'\n"), 1);
    assert_eq!(sh("env X=1 \"$sh\" -c 'echo hi'\n"), 1);
    assert_eq!(sh("xargs \"$sh\" -c 'echo hi'\n"), 1);
    assert_eq!(sh("sudo $opts bash -c 'echo hi'\n"), 1);
    assert_eq!(sh("exec \"$sh\" -c 'echo hi'\n"), 1);
}

// frob:ticket 01M936GB3GGY4FHPHYF48GG84N
// frob:tests crates/grimble-check/src/log/bash_eval.rs::peel
#[test]
fn bash_static_wrapped_commands_and_queries_stay_resolved() {
    let sh = |t: &str| unresolved("a.sh", Language::Shell, t);
    assert_eq!(sh("sudo bash -c 'echo hi'\n"), 0);
    assert_eq!(sh("sudo echo \"$x\"\n"), 0);
    assert_eq!(sh("command -v \"$tool\"\n"), 0);
    assert_eq!(sh("exec\n"), 0);
}

// frob:ticket 01M936GBFZRZTYK9XE2DSMR346
// frob:tests crates/grimble-check/src/log/lang_bash.rs::scan_script
#[test]
fn bash_a_function_defined_by_an_eval_shadows_the_builtin_after_it() {
    // the shadowed `echo` is no direct output; the universal model still sees a call there, so
    // the file is reported unresolved instead of clean
    assert!(
        !sh("eval 'echo() { true; }'
echo hi
")
        .contains(&"sh.echo".to_owned())
    );
}

// frob:ticket 01M936GBFZRZTYK9XE2DSMR346
// frob:tests crates/grimble-check/src/log/lang_bash.rs::scan_script
#[test]
fn bash_a_wrapper_function_defined_by_an_eval_is_a_wrapper_for_the_caller() {
    assert_eq!(
        sh("eval 'die() { echo x >&2; }'
die
"),
        ["sh.die", "sh.stderr-redirect"]
    );
}

// frob:ticket 01M936GBFZRZTYK9XE2DSMR346
// frob:tests crates/grimble-check/src/log/lang_bash.rs::scan_script
#[test]
fn bash_functions_defined_by_a_child_shell_do_not_reach_the_caller() {
    assert_eq!(sh("bash -c 'echo() { true; }'\necho hi\n"), ["sh.echo"]);
}

// frob:ticket 01M936GBXNS7H5697EV4ERGGG5
// frob:tests crates/grimble-check/src/log/lang_c.rs::define
#[test]
fn c_macro_body_that_cannot_be_parsed_is_unresolved() {
    let deep = format!("#define M {}1{}\n", "(".repeat(256), ")".repeat(256));
    assert_eq!(unresolved("a.c", Language::C, &deep), 1);
}

// frob:ticket 01M936GBXNS7H5697EV4ERGGG5
// frob:tests crates/grimble-check/src/log/lang_c.rs::define
#[test]
fn c_macro_body_that_parses_is_not_unresolved() {
    let src = "#define LOG(m) fprintf(stderr, \"%s\", m)\n";
    assert_eq!(unresolved("a.c", Language::C, src), 0);
}

// frob:ticket 01M93J00P4HSAHQPZE07WZ5B32
// frob:tests crates/grimble-check/src/log/bash_eval.rs::shell_c_target
#[test]
fn bash_dynamic_command_word_with_dash_c_is_unresolved() {
    let sh = |t: &str| unresolved("a.sh", Language::Shell, t);
    assert_eq!(sh("\"$sh\" -c 'echo hi'\n"), 1);
    assert_eq!(sh("${SHELL:-/bin/sh} -lc 'echo hi'\n"), 1);
    assert_eq!(sh("$sh -c \"$cmd\"\n"), 1);
}

// frob:ticket 01M93J00P4HSAHQPZE07WZ5B32
// frob:tests crates/grimble-check/src/log/bash_eval.rs::shell_c_target
#[test]
fn bash_dynamic_command_word_without_dash_c_is_not_unresolved() {
    let sh = |t: &str| unresolved("a.sh", Language::Shell, t);
    assert_eq!(sh("\"$tool\" --version\n"), 0);
    assert_eq!(sh("$EDITOR notes.txt\n"), 0);
}

// frob:ticket 01M93J08X6PHHGBJABJCHTT22M
// frob:tests crates/grimble-check/src/log/lang_bash.rs::through_wrappers
#[test]
fn bash_output_run_through_a_wrapper_is_direct_output() {
    assert_eq!(sh("env echo hi\n"), ["sh.echo"]);
    assert_eq!(sh("sudo -u root echo hi\n"), ["sh.echo"]);
    assert_eq!(sh("exec echo hi\n"), ["sh.echo"]);
    assert_eq!(sh("nohup printf '%s' hi\n"), ["sh.printf"]);
    assert_eq!(sh("xargs echo hi\n"), ["sh.echo"]);
}

// frob:ticket 01M93J08X6PHHGBJABJCHTT22M
// frob:tests crates/grimble-check/src/log/lang_bash.rs::through_wrappers
#[test]
fn bash_wrapper_output_runs_the_program_not_a_shadowing_function() {
    assert_eq!(sh("echo() { :; }\nenv echo hi\n"), ["sh.echo"]);
}

// frob:ticket 01M93J08X6PHHGBJABJCHTT22M
// frob:tests crates/grimble-check/src/log/lang_bash.rs::through_wrappers
#[test]
fn bash_wrapped_output_that_is_captured_or_not_output_is_clean() {
    assert!(sh("sudo echo hi > out.txt\n").is_empty());
    assert!(sh("env echo hi | grep h\n").is_empty());
    assert!(sh("sudo printf -v x hi\n").is_empty());
    assert!(sh("exec 2>&1\n").is_empty());
}

// frob:ticket 01M93J09A4D6V91ZPCETA2E00M
// frob:tests crates/grimble-check/src/log/bash_eval.rs::script_after_options
#[test]
fn bash_dash_c_script_behind_dash_dash_or_a_later_option_is_followed() {
    assert_eq!(sh("bash -c -- 'echo hi'\n"), ["sh.echo"]);
    assert_eq!(sh("bash -c -x 'echo hi'\n"), ["sh.echo"]);
    assert_eq!(sh("bash -c -o pipefail 'echo hi' name\n"), ["sh.echo"]);
}

// frob:ticket 01M93J09A4D6V91ZPCETA2E00M
// frob:tests crates/grimble-check/src/log/bash_eval.rs::script_after_options
#[test]
fn bash_dash_c_with_only_options_after_it_has_no_script() {
    assert!(sh("bash -c --\n").is_empty());
    assert!(sh("bash -c -x\n").is_empty());
}

// frob:ticket 01M93J09R6KD0SCSWP2GMJX4XV
// frob:tests crates/grimble-check/src/log/bash_eval.rs::reads_stdin_script
#[test]
fn bash_shell_fed_its_script_on_stdin_is_unresolved() {
    let sh = |t: &str| unresolved("a.sh", Language::Shell, t);
    assert_eq!(sh("bash <<'EOF'\necho hi\nEOF\n"), 1);
    assert_eq!(sh("bash <<< 'echo hi'\n"), 1);
    assert_eq!(sh("curl -fsSL \"$url\" | bash\n"), 1);
    assert_eq!(sh("curl -fsSL \"$url\" | sudo bash -s -- --yes\n"), 1);
}

// frob:ticket 01M93J09R6KD0SCSWP2GMJX4XV
// frob:tests crates/grimble-check/src/log/bash_eval.rs::reads_stdin_script
#[test]
fn bash_shell_with_a_script_file_or_command_is_not_stdin_unresolved() {
    let sh = |t: &str| unresolved("a.sh", Language::Shell, t);
    assert_eq!(sh("bash script.sh <<< 'x'\n"), 0);
    assert_eq!(sh("echo x | bash \"$script\"\n"), 0);
    assert_eq!(sh("bash -c 'true' <<< 'x'\n"), 0);
    assert_eq!(sh("echo x | cat\n"), 0);
    assert_eq!(sh("bash\n"), 0);
}

// frob:ticket 01M93J0A4EP5XQJKT6HBJKJ9AK
// frob:tests crates/grimble-check/src/log/lang_bash.rs::visit
#[test]
fn bash_substitution_in_an_unquoted_heredoc_body_is_scanned() {
    assert_eq!(
        sh("cat <<EOF\n$(echo hi >&2)\nEOF\n"),
        ["sh.stderr-redirect"]
    );
}

// frob:ticket 01M93J0A4EP5XQJKT6HBJKJ9AK
// frob:tests crates/grimble-check/src/log/lang_bash.rs::visit
#[test]
fn bash_quoted_heredoc_body_is_literal_text() {
    assert!(sh("cat <<'EOF'\n$(echo hi >&2)\nEOF\n").is_empty());
}

// frob:ticket 01M9Y82ESFMVZB7ZZJHAPQPMJQ
// frob:tests crates/grimble-check/src/log/lang_bash.rs::aliased_heads
#[test]
fn bash_an_aliased_echo_is_still_direct_output_and_a_quiet_alias_is_not() {
    assert_eq!(sh("alias say=echo\nsay hi\n"), vec!["sh.echo"]);
    assert_eq!(sh("alias a=b\nalias b=echo\na hi\n"), vec!["sh.echo"]);
    assert!(sh("alias ll=ls\nll\n").is_empty());
    // an `echo` function shadows the alias target, so the use is not the builtin
    assert!(sh("echo() { :; }\nalias say=echo\nsay hi\n").is_empty());
}

// frob:ticket 01M9Y82ESFMVZB7ZZJHAPQPMJQ
// frob:tests crates/grimble-check/src/log/lang_python.rs::scan
#[test]
fn python_import_aliases_and_print_rebinding_resolve_through_the_scanners_own_resolver() {
    let py = |t: &str| atoms("a.py", Language::Python, t);
    assert_eq!(
        py("import sys as s\ns.stdout.write('x')\n"),
        ["py.sys-stdout"]
    );
    assert_eq!(
        py("from builtins import print as p\np('x')\n"),
        ["py.print"]
    );
    assert_eq!(py("p = print\np('x')\n"), ["py.print"]);
    assert!(py("def print(*a): pass\nprint('x')\n").is_empty());
    assert!(py("from logging import getLogger as g\ng('a').info('x')\n").is_empty());
}

// frob:ticket 01M9YTPX918N1TK7PVE583CNPP
// frob:tests crates/grimble-check/src/log/lang_rust.rs::resolve_parts
#[test]
fn rust_use_aliases_qualified_names_and_shadows_resolve_through_the_scanners_own_resolver() {
    let rs = |t: &str| atoms("a.rs", Language::Rust, t);
    assert_eq!(
        rs("use std::println as p; fn f() { p!(\"x\"); }"),
        ["rust.println"]
    );
    assert_eq!(
        rs("use std::io as sio; fn f() { sio::stdout().write_all(b\"x\").ok(); }"),
        ["rust.io-stdout"]
    );
    assert_eq!(rs("fn f() { std::println!(\"x\"); }"), ["rust.println"]);
    // a logging macro under an alias is not direct output
    assert!(rs("use log::info as i; fn f() { i!(\"x\"); }").is_empty());
    assert!(rs("use tracing::{info as i}; fn f() { i!(\"x\"); }").is_empty());
    // a local macro or the same name from another crate is not the std macro
    assert!(rs("macro_rules! println { () => {}; } fn f() { println!(); }").is_empty());
    assert!(rs("use mylib::println; fn f() { println!(\"x\"); }").is_empty());
    // an unresolvable name keeps its written name
    assert_eq!(rs("fn f() { println!(\"x\"); }"), ["rust.println"]);
}

// frob:ticket 01M9YWAZGANWJKA06YPX5YM7F7
// frob:tests crates/grimble-check/src/log/lang_js.rs::path_of_name
#[test]
fn js_import_aliases_namespaces_and_shadows_resolve_through_the_scanners_own_resolver() {
    let js = |t: &str| atoms("a.js", Language::JavaScript, t);
    assert_eq!(
        js("import {log as l} from 'console'; l('x');"),
        ["js.console-log"]
    );
    assert_eq!(
        js("import * as c from 'node:console'; c.log('x');"),
        ["js.console-log"]
    );
    assert_eq!(js("const {log: l} = console; l('x');"), ["js.console-log"]);
    assert!(js("const console = {log(){}}; console.log('x');").is_empty());
    assert!(js("function f(console){ console.log('x'); }").is_empty());
    assert!(js("foo.log('x');").is_empty());
    assert_eq!(js("console.log('x');"), ["js.console-log"]);
}

// frob:ticket 01M9YWAZGANWJKA06YPX5YM7F7
// frob:tests crates/grimble-check/src/log/lang_java.rs::visit
#[test]
fn java_static_imports_shadows_and_field_aliases_resolve() {
    assert_eq!(
        java("import static java.lang.System.out; class A { void f(){ out.println(\"x\"); } }"),
        ["java.system-out"]
    );
    assert_eq!(
        java("class A { void f(){ java.lang.System.out.println(\"x\"); } }"),
        ["java.system-out"]
    );
    assert!(
        java("class A { void f(){ Object System = null; System.out.println(\"x\"); } }").is_empty()
    );
    assert!(
        java("import my.System; class A { void f(){ System.out.println(\"x\"); } }").is_empty()
    );
    assert!(java("class A { PrintStream out; void f(){ out.println(\"x\"); } }").is_empty());
    assert_eq!(
        java("class A { void f(){ PrintStream o = System.out; o.println(\"x\"); } }"),
        ["java.system-out"]
    );
    assert!(java("class A { void f(PrintStream o){ o.println(\"x\"); } }").is_empty());
}

// frob:ticket 01M9YWAZGANWJKA06YPX5YM7F7
// frob:tests crates/grimble-check/src/log/lang_c.rs::define
#[test]
fn c_and_cpp_defines_using_namespace_aliases_and_shadows_resolve() {
    assert_eq!(
        c("#include <stdio.h>\n#define P printf\nvoid f(){ P(\"x\"); }"),
        ["c.stdio-out"]
    );
    assert!(c("void f(int printf){ printf(1); }").is_empty());
    assert!(c("static void printf(const char*s){} void f(){ printf(\"x\"); }").is_empty());
    assert_eq!(c("void f(){ puts(\"x\"); }"), ["c.stdio-out"]);
    assert_eq!(
        cpp("#include <iostream>\nusing std::cout; void f(){ cout << 1; }"),
        ["c.cpp-streams"]
    );
    assert_eq!(
        cpp("#include <iostream>\nnamespace s = std; void f(){ s::cout << 1; }"),
        ["c.cpp-streams"]
    );
    assert!(cpp("void f(){ int cout=0; cout << 1; }").is_empty());
    assert!(
        cpp("namespace my { int cout; } using namespace my; void f(){ cout << 1; }").is_empty()
    );
}

// frob:ticket 01M9YWAZGANWJKA06YPX5YM7F7
// frob:tests crates/grimble-check/src/log/lang_csharp.rs::scan
#[test]
fn csharp_usings_aliases_and_a_file_declared_type_shadow_resolve() {
    let cs = |t: &str| atoms("a.cs", Language::CSharp, t);
    let call = "class A { void F(){ Console.WriteLine(1); } }";
    assert_eq!(cs(&format!("using System; {call}")), ["cs.console-write"]);
    assert_eq!(
        cs("using C = System.Console; class A { void F(){ C.WriteLine(1); } }"),
        ["cs.console-write"]
    );
    assert_eq!(
        cs("using static System.Console; class A { void F(){ WriteLine(1); } }"),
        ["cs.console-write"]
    );
    assert_eq!(
        cs("using S = System; class A { void F(){ S.Console.WriteLine(1); } }"),
        ["cs.console-write"]
    );
    assert!(
        cs("using System; class Console { public static void WriteLine(int x){} } class A { void F(){ Console.WriteLine(1); } }")
            .is_empty()
    );
    assert!(
        cs("using System; class A { void F(){ var Console = new X(); Console.WriteLine(1); } }")
            .is_empty()
    );
    assert!(cs(call).is_empty());
}

// frob:ticket 01M9YWAZGANWJKA06YPX5YM7F7
// frob:tests crates/grimble-check/src/log/lang_zig.rs::path_of
#[test]
fn zig_import_aliases_shadows_and_unresolved_names_resolve() {
    let std = "const std = @import(\"std\"); ";
    assert_eq!(
        zig("const dbg = @import(\"std\").debug; pub fn f() void { dbg.print(\"x\", .{}); }"),
        ["zig.debug-print"]
    );
    assert_eq!(
        zig(&format!(
            "{std}const p = std.debug.print; pub fn f() void {{ p(\"x\", .{{}}); }}"
        )),
        ["zig.debug-print"]
    );
    assert!(
        zig(&format!(
            "{std}pub fn f(std: anytype) void {{ std.debug.print(\"x\", .{{}}); }}"
        ))
        .is_empty()
    );
    assert!(
        zig("const std = struct { const debug = struct { fn print(a: u8, b: u8) void {} }; }; pub fn f() void { std.debug.print(1, 2); }")
            .is_empty()
    );
    assert_eq!(
        zig("pub fn f() void { std.debug.print(\"x\", .{}); }"),
        ["zig.debug-print"]
    );
}
