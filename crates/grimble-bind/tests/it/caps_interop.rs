//! CAP001 for reflection, native interop and eval forms (ticket S3EC85S): C# reflection and
//! `DllImport`, Rust `extern` blocks, `libc` calls, `transmute`, inline assembly, and JavaScript
//! `require` / `eval` / `Function`. Every form is resolved through the language's import system;
//! a spelled lookalike that is a local binding names nothing, and a form whose target cannot be
//! resolved is reported as an uncertain use, never passed silently.

// frob:ticket 01M64230AR8DHJZY9QQS3EC85S

use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

fn bind_src(rel: &str, text: &str, body: &str) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("src")).unwrap();
    std::fs::create_dir_all(dir.path().join("design")).unwrap();
    std::fs::write(dir.path().join(rel), text).unwrap();
    let model =
        format!("grimble = \"2\";\nmodule m;\nnode a : trusted {{\n  owns \"src/**\";\n{body}}}\n");
    std::fs::write(dir.path().join("design/model.grmb"), &model).unwrap();
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
    let files = ModelFiles::new().with_file("design/model.grmb", model.into_bytes());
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

/// (atom, certain) of every CAP001 finding of `text` in file `rel`, ungranted.
fn cap001(rel: &str, text: &str) -> Vec<(String, bool)> {
    let b = bind_src(rel, text, "");
    let mut v: Vec<_> = b
        .findings
        .iter()
        .filter(|f| f.rule == "CAP001")
        .map(|f| {
            (
                f.anchor.trim_start_matches("cap/node/a/").to_owned(),
                f.reason.is_none(),
            )
        })
        .collect();
    v.sort();
    v.dedup();
    v
}

/// True when `atom` is reported certain, or (for `certain == false`) as an unresolved receiver.
fn has(found: &[(String, bool)], atom: &str, certain: bool) -> bool {
    let anchor = if certain {
        atom.to_owned()
    } else {
        format!("{atom}/receiver")
    };
    found.iter().any(|(a, c)| *a == anchor && *c == certain)
}

fn lacks(found: &[(String, bool)], atom: &str) -> bool {
    !found
        .iter()
        .any(|(a, _)| a == atom || *a == format!("{atom}/receiver"))
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn c01_csharp_literal_reflection_chain_resolves_to_the_target() {
    let found = cap001(
        "src/x.cs",
        "using System;\nclass A { void Go(){ Type.GetType(\"System.Diagnostics.Process\").GetMethod(\"Start\").Invoke(null, null); } }\n",
    );
    assert!(has(&found, "process.spawn", true), "{found:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn c01_csharp_computed_method_name_is_unresolved() {
    let found = cap001(
        "src/x.cs",
        "using System;\nclass A { void Go(string n){ Type.GetType(\"System.Diagnostics.Process\").GetMethod(n).Invoke(null, null); } }\n",
    );
    assert!(has(&found, "process.spawn", false), "{found:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn c02_csharp_computed_type_name_is_unresolved() {
    let found = cap001(
        "src/x.cs",
        "using System;\nclass A { void Go(string n){ Activator.CreateInstance(Type.GetType(n)); } }\n",
    );
    // an empty callee collapses into one unresolved finding (ticket NCV14W4)
    assert!(
        has(&found, "unbounded-effect/opaque-value", false),
        "{found:?}"
    );
    assert!(lacks(&found, "process.spawn"), "{found:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn c02_csharp_dllimport_is_native_interop() {
    let found = cap001(
        "src/x.cs",
        "using System.Runtime.InteropServices;\nclass A { [DllImport(\"libc\")] static extern int system(string c); }\n",
    );
    assert!(has(&found, "ffi", true), "{found:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn c02_csharp_qualified_dllimport_is_native_interop() {
    let found = cap001(
        "src/x.cs",
        "class A { [System.Runtime.InteropServices.DllImport(\"libc\")] static extern int system(string c); }\n",
    );
    assert!(has(&found, "ffi", true), "{found:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn c02_csharp_function_pointer_marshalling_is_native_interop() {
    let found = cap001(
        "src/x.cs",
        "using System.Runtime.InteropServices;\nclass A { void Go(System.IntPtr p){ Marshal.GetDelegateForFunctionPointer(p, typeof(int)); } }\n",
    );
    assert!(has(&found, "ffi", true), "{found:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn c02_csharp_native_library_load_is_native_interop() {
    let found = cap001(
        "src/x.cs",
        "using System.Runtime.InteropServices;\nclass A { void Go(){ NativeLibrary.Load(\"x\"); } }\n",
    );
    assert!(has(&found, "ffi", true), "{found:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn c02_csharp_assembly_load_from_a_path_is_unresolved_eval() {
    let found = cap001(
        "src/x.cs",
        "using System.Reflection;\nclass A { void Go(string p){ Assembly.LoadFrom(p); } }\n",
    );
    assert!(has(&found, "code.eval", false), "{found:?}");
}

// frob:ticket 01M9P4T5X2T7QV50N9HGF0PADE
// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn csharp_web_client_and_web_socket_members_are_net_connects() {
    let client = cap001(
        "src/x.cs",
        "using System.Net;\nclass A { void Go(string u){ new WebClient().DownloadStringTaskAsync(u); } }\n",
    );
    assert!(has(&client, "net.connect", true), "{client:?}");
    let socket = cap001(
        "src/x.cs",
        "using System.Net.WebSockets;\nclass A { void Go(System.Uri u){ var w = new ClientWebSocket(); w.ConnectAsync(u, default); } }\n",
    );
    assert!(has(&socket, "net.connect", true), "{socket:?}");
}

// frob:ticket 01M9P4T5X2T7QV50N9HGF0PADE
// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn csharp_zip_extraction_is_an_fs_write() {
    let found = cap001(
        "src/x.cs",
        "using System.IO.Compression;\nclass A { void Go(string z, string d){ ZipFile.ExtractToDirectory(z, d); } }\n",
    );
    assert!(has(&found, "fs.write", true), "{found:?}");
}

// frob:ticket 01M9P4T5X2T7QV50N9HGF0PADE
// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn csharp_runtime_compilation_and_app_domain_load_are_code_eval() {
    let script = cap001(
        "src/x.cs",
        "class A { void Go(string s){ Microsoft.CodeAnalysis.CSharp.Scripting.CSharpScript.EvaluateAsync(s); } }\n",
    );
    // A spelled eval is never certain (resolved_only), so it is a May use.
    assert!(has(&script, "code.eval", false), "{script:?}");
    let domain = cap001(
        "src/x.cs",
        "using System;\nclass A { void Go(byte[] b){ AppDomain.CurrentDomain.Load(b); } }\n",
    );
    assert!(has(&domain, "code.eval", false), "{domain:?}");
}

// frob:ticket 01M9P4T5X2T7QV50N9HGF0PADE
// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn csharp_local_zip_file_class_names_nothing() {
    let found = cap001(
        "src/x.cs",
        "class ZipFile { public static void ExtractToDirectory(string a, string b){} }\nclass A { void Go(){ ZipFile.ExtractToDirectory(\"a\", \"b\"); } }\n",
    );
    assert!(lacks(&found, "fs.write"), "{found:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn c02_csharp_local_marshal_class_names_nothing() {
    let found = cap001(
        "src/x.cs",
        "class Marshal { public static void GetDelegateForFunctionPointer(int a){} }\nclass A { void Go(){ Marshal.GetDelegateForFunctionPointer(1); } }\n",
    );
    assert!(lacks(&found, "ffi"), "{found:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn r07_rust_extern_block_and_call_are_native_interop() {
    let found = cap001(
        "src/x.rs",
        "extern \"C\" { fn system(c: *const i8) -> i32; }\npub fn go(c: *const i8) { unsafe { system(c); } }\n",
    );
    assert!(has(&found, "ffi", true), "{found:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn r07_rust_unsafe_extern_block_is_native_interop() {
    let found = cap001(
        "src/x.rs",
        "unsafe extern \"C\" { pub safe fn getpid() -> i32; }\npub fn go() -> i32 { getpid() }\n",
    );
    assert!(has(&found, "ffi", true), "{found:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn r07_rust_libc_call_is_native_interop() {
    let found = cap001(
        "src/x.rs",
        "pub fn go(c: *const i8) { unsafe { libc::system(c); } }\n",
    );
    assert!(has(&found, "ffi", true), "{found:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn r08_rust_aliased_libc_call_is_native_interop() {
    let found = cap001(
        "src/x.rs",
        "use libc as l;\npub fn go(c: *const i8) { unsafe { l::system(c); } }\n",
    );
    assert!(has(&found, "ffi", true), "{found:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn r08_rust_imported_libc_function_is_native_interop() {
    let found = cap001(
        "src/x.rs",
        "use libc::system;\npub fn go(c: *const i8) { unsafe { system(c); } }\n",
    );
    assert!(has(&found, "ffi", true), "{found:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn r08_rust_libc_glob_import_is_unresolved() {
    let found = cap001(
        "src/x.rs",
        "use libc::*;\npub fn go(c: *const i8) { unsafe { system(c); } }\n",
    );
    assert!(has(&found, "ffi", false), "{found:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn r08_rust_dynamic_library_load_is_native_interop() {
    let found = cap001(
        "src/x.rs",
        "pub fn go() { unsafe { let _ = libloading::Library::new(\"x\"); } }\n",
    );
    assert!(has(&found, "ffi", true), "{found:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn r11_rust_transmute_is_an_unsafe_escape() {
    let found = cap001(
        "src/x.rs",
        "pub fn go(p: *const ()) { let f: fn() = unsafe { std::mem::transmute(p) }; f(); }\n",
    );
    assert!(has(&found, "unsafe", true), "{found:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn r11_rust_imported_transmute_is_an_unsafe_escape() {
    let found = cap001(
        "src/x.rs",
        "use std::mem::transmute;\npub fn go(p: *const ()) { let f: fn() = unsafe { transmute(p) }; f(); }\n",
    );
    assert!(has(&found, "unsafe", true), "{found:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn r22_rust_inline_asm_is_an_unsafe_escape() {
    let found = cap001(
        "src/x.rs",
        "pub fn go() { unsafe { core::arch::asm!(\"nop\"); } }\n",
    );
    assert!(has(&found, "unsafe", true), "{found:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn r22_rust_imported_asm_is_an_unsafe_escape() {
    let found = cap001(
        "src/x.rs",
        "use std::arch::asm;\npub fn go() { unsafe { asm!(\"nop\"); } }\n",
    );
    assert!(has(&found, "unsafe", true), "{found:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn r22_rust_arch_glob_import_is_unresolved() {
    let found = cap001(
        "src/x.rs",
        "use std::arch::*;\npub fn go() { unsafe { asm!(\"nop\"); } }\n",
    );
    assert!(has(&found, "unsafe", false), "{found:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn r22_rust_local_libc_module_names_nothing() {
    let found = cap001(
        "src/x.rs",
        "mod libc { pub fn system(_c: i32) {} }\npub fn go() { libc::system(1); }\n",
    );
    assert!(lacks(&found, "ffi"), "{found:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn r22_rust_local_function_named_like_libc_names_nothing() {
    let found = cap001(
        "src/x.rs",
        "fn system(_c: i32) {}\npub fn go() { system(1); }\n",
    );
    assert!(lacks(&found, "ffi"), "{found:?}");
    assert!(lacks(&found, "process.spawn"), "{found:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn t02_javascript_computed_require_is_unresolved() {
    let found = cap001("src/x.js", "function go(n){ return require(n); }\n");
    // an empty callee collapses into one unresolved finding (ticket NCV14W4)
    assert!(
        has(&found, "unbounded-effect/opaque-value", false),
        "{found:?}"
    );
    assert!(lacks(&found, "process.spawn"), "{found:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn t02_javascript_computed_import_is_unresolved() {
    let found = cap001("src/x.js", "async function go(n){ return import(n); }\n");
    // an empty callee collapses into one unresolved finding (ticket NCV14W4)
    assert!(
        has(&found, "unbounded-effect/opaque-value", false),
        "{found:?}"
    );
    assert!(lacks(&found, "process.spawn"), "{found:?}");
}

// frob:ticket 01M9NGEDP6H53RDBK254SWQQ64
// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn t02_javascript_eval_is_a_certain_eval() {
    let found = cap001("src/x.js", "function go(s){ return eval(s); }\n");
    assert!(has(&found, "code.eval", true), "{found:?}");
}

// frob:ticket 01M9NGEDP6H53RDBK254SWQQ64
// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn t02_javascript_function_constructor_is_a_certain_eval() {
    let found = cap001("src/x.js", "function go(s){ return new Function(s)(); }\n");
    assert!(has(&found, "code.eval", true), "{found:?}");
}

// frob:ticket 01M9NGEDP6H53RDBK254SWQQ64
// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn t02_javascript_aliased_eval_is_a_certain_eval() {
    let found = cap001(
        "src/x.js",
        "const e = eval;\nfunction go(s){ return e(s); }\n",
    );
    assert!(has(&found, "code.eval", true), "{found:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn t02_javascript_literal_require_resolves_to_the_module() {
    let found = cap001(
        "src/x.js",
        "const cp = require(\"child_process\");\nfunction go(c){ return cp.exec(c); }\n",
    );
    assert!(has(&found, "process.spawn", true), "{found:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn t02_javascript_parameter_named_require_names_nothing() {
    let found = cap001(
        "src/x.js",
        "function go(require, n){ return require(n); }\n",
    );
    assert!(lacks(&found, "code.eval"), "{found:?}");
    assert!(lacks(&found, "process.spawn"), "{found:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn t02_javascript_parameter_named_eval_names_nothing() {
    let found = cap001("src/x.js", "function go(eval, n){ return eval(n); }\n");
    assert!(lacks(&found, "code.eval"), "{found:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn t02_javascript_process_dlopen_is_native_interop() {
    let found = cap001(
        "src/x.js",
        "function go(m, f){ return process.dlopen(m, f); }\n",
    );
    assert!(has(&found, "ffi", true), "{found:?}");
}

// frob:ticket 01M9NGEDP6H53RDBK254SWQQ64
// frob:tests crates/grimble-bind/src/caps.rs::builtin_eval_is_certain
#[test]
fn typescript_vm_run_in_new_context_is_a_certain_eval() {
    let found = cap001(
        "src/x.ts",
        "import vm from \"vm\";\nexport function h(s: string) { return vm.runInNewContext(s); }\n",
    );
    assert!(has(&found, "code.eval", true), "{found:?}");
}

// frob:ticket 01M9NGEGJNYGC5K5WEP65CWY7V
// frob:tests crates/grimble-bind/src/caps.rs::observe
#[test]
fn a_python_parameter_or_literal_local_named_like_a_module_is_not_the_module() {
    for src in [
        "import os\n\n\ndef a(os):\n    return os.system('x')\n",
        "import requests\n\n\ndef h(requests):\n    requests.get('x')\n",
        "import socket\n\n\ndef i(socket):\n    socket.create_connection(('h', 1))\n",
        "import urllib\n\n\ndef j(urllib):\n    urllib.request.urlopen('x')\n",
        "def k():\n    open = lambda p: p\n    return open('x')\n",
    ] {
        let found = cap001("src/x.py", src);
        assert!(found.is_empty(), "{src}: {found:?}");
    }
    let real = cap001(
        "src/x.py",
        "import os\n\n\ndef a():\n    return os.system('x')\n",
    );
    assert!(has(&real, "process.spawn", true), "{real:?}");
}

// frob:ticket 01M9P4T2DVTE4SV6SDWG5THRXN
// frob:tests crates/grimble-bind/src/caps.rs::scan_rust_unsafe
#[test]
fn rust_unsafe_block_raises_the_unsafe_atom() {
    let found = cap001(
        "src/x.rs",
        "pub fn go(p: *const u8) -> u8 { unsafe { *p } }\n",
    );
    assert!(has(&found, "unsafe", true), "{found:?}");
}

// frob:ticket 01M9P4T2DVTE4SV6SDWG5THRXN
// frob:tests crates/grimble-bind/src/caps.rs::scan_rust_unsafe
#[test]
fn rust_unsafe_fn_raises_the_unsafe_atom() {
    let found = cap001("src/x.rs", "pub unsafe fn go(p: *const u8) -> u8 { *p }\n");
    assert!(has(&found, "unsafe", true), "{found:?}");
}

// frob:ticket 01M9P4T2DVTE4SV6SDWG5THRXN
// frob:tests crates/grimble-bind/src/caps.rs::scan_rust_unsafe
#[test]
fn rust_safe_code_and_spelled_unsafe_raise_nothing() {
    let found = cap001(
        "src/x.rs",
        "// unsafe { x }\npub fn go() -> &'static str { \"unsafe { x }\" }\n",
    );
    assert!(!has(&found, "unsafe", true), "{found:?}");
}
