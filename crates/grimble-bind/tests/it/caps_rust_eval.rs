//! Rust `code.eval` (ticket 01MAF11RCDM9Y1X36MSJ51V8XB): engines and interpreters given source
//! text (rhai, mlua, pyo3, rustpython, wasmtime, evalexpr) and a shell or interpreter spawned with a
//! command string are certain `code.eval` uses; an unprovable receiver or an argument list that cannot
//! be followed is Unresolved; a lookalike type, a script file, a named program, `libloading` and
//! text in a string or comment are not `code.eval`.

// frob:ticket 01MAF11RCDM9Y1X36MSJ51V8XB

use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

fn model(grants: &str) -> String {
    format!(
        "grimble = \"2\";\nmodule m;\nnode a : trusted {{\n  owns \"src/a/**\";\n  {grants}\n}}\n"
    )
}

fn bind_with(src: &str, grants: &str) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("design")).unwrap();
    let p = dir.path().join("src/a/lib.rs");
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, src).unwrap();
    let m = model(grants);
    std::fs::write(dir.path().join("design/model.grmb"), &m).unwrap();
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
    let mf = ModelFiles::new().with_file("design/model.grmb", m.into_bytes());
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

/// `Some(certain)` for each `code.eval` CAP001 finding of node `a`, sorted.
fn eval(src: &str) -> Vec<bool> {
    let mut v: Vec<bool> = bind_with(src, "")
        .findings
        .iter()
        .filter(|f| f.rule == "CAP001" && f.anchor.starts_with("cap/node/a/code.eval"))
        .map(|f| f.reason.is_none())
        .collect();
    v.sort_unstable();
    v.dedup();
    v
}

fn body(imports: &str, params: &str, stmt: &str) -> String {
    format!("{imports}\n\npub fn go({params}) {{\n    {stmt}\n}}\n")
}

// frob:tests crates/grimble-bind/src/caps/rust_eval.rs::method_calls
#[test]
fn engine_methods_on_a_proven_receiver_are_certain() {
    let cases = [
        body(
            "use rhai::Engine;",
            "e: &Engine, s: &str",
            "let _ = e.eval::<i64>(s);",
        ),
        body(
            "use rhai::Engine;",
            "e: &Engine",
            "let _ = e.run_file(\"x.rhai\".into());",
        ),
        body(
            "use mlua::Lua;",
            "l: &Lua, s: &str",
            "l.load(s).exec().unwrap();",
        ),
        body(
            "use pyo3::Python;",
            "py: Python<'_>, s: &str",
            "let _ = py.eval(s, None, None);",
        ),
        body(
            "use rustpython_vm::VirtualMachine;",
            "vm: &VirtualMachine, s: &str",
            "let _ = vm.run_code_string(todo!(), s, String::new());",
        ),
        body(
            "use wasmtime::Linker;",
            "l: &Linker<()>",
            "let _ = l.instantiate(todo!(), todo!());",
        ),
        body(
            "use boa_engine::Context;",
            "c: &mut Context",
            "let _ = c.eval(todo!());",
        ),
    ];
    for src in cases {
        assert_eq!(eval(&src), vec![true], "{src}");
    }
}

// frob:tests crates/grimble-bind/src/caps/rust_eval.rs::path_calls
#[test]
fn running_functions_by_path_are_certain() {
    let cases = [
        body(
            "use pyo3::types::PyModule;",
            "py: pyo3::Python<'_>",
            "let _ = PyModule::from_code(py, \"x = 1\", \"f.py\", \"m\");",
        ),
        body(
            "use wasmtime::Instance;",
            "",
            "let _ = Instance::new(todo!(), todo!(), &[]);",
        ),
        body("", "s: &str", "let _ = evalexpr::eval(s);"),
    ];
    for src in cases {
        assert_eq!(eval(&src), vec![true], "{src}");
    }
}

// frob:tests crates/grimble-bind/src/caps/rust_eval.rs::spawn_calls
#[test]
fn a_shell_or_interpreter_with_a_command_flag_is_certain() {
    let cases = [
        "std::process::Command::new(\"sh\").arg(\"-c\").arg(s).status().unwrap();",
        "std::process::Command::new(\"/bin/bash\").args([\"-lc\", s]).output().unwrap();",
        "std::process::Command::new(\"cmd\").args([\"/C\", s]).spawn().unwrap();",
        "std::process::Command::new(\"powershell.exe\").args([\"-NoProfile\", \"-Command\", s]).spawn().unwrap();",
        "std::process::Command::new(\"python3\").arg(\"-c\").arg(s).status().unwrap();",
        "std::process::Command::new(\"node\").arg(\"-e\").arg(s).status().unwrap();",
        "std::process::Command::new(\"env\").args([\"sh\", \"-c\", s]).status().unwrap();",
        "let mut c = std::process::Command::new(\"sh\");\n    c.arg(\"-c\");\n    c.arg(s);\n    c.status().unwrap();",
    ];
    for stmt in cases {
        let src = body("", "s: &str", stmt);
        assert_eq!(eval(&src), vec![true], "{stmt}");
    }
}

// frob:tests crates/grimble-bind/src/caps/rust_eval.rs::judge
#[test]
fn what_cannot_be_followed_is_unresolved_never_clean() {
    let cases = [
        // a receiver whose type is not proven, in a file that names the engine crate
        body(
            "use rhai as _;",
            "e: &impl Sized, s: &str",
            "let _ = e.eval(s);",
        ),
        // a shell given an argument list that is not an array
        body(
            "",
            "v: Vec<String>",
            "std::process::Command::new(\"sh\").args(v).status().unwrap();",
        ),
        // a shell with no arguments at all reads its script from standard input
        body(
            "",
            "",
            "std::process::Command::new(\"sh\").status().unwrap();",
        ),
        // a builder passed on may gain the flag elsewhere
        body(
            "fn add(_: &mut std::process::Command) {}",
            "",
            "let mut c = std::process::Command::new(\"sh\");\n    add(&mut c);\n    c.status().unwrap();",
        ),
        // a program built at run time given a literal command flag
        body(
            "",
            "p: &str, s: &str",
            "std::process::Command::new(p).arg(\"-c\").arg(s).status().unwrap();",
        ),
        // the flag is added under a branch
        body(
            "",
            "s: &str, b: bool",
            "let mut c = std::process::Command::new(\"sh\");\n    if b { c.arg(\"-c\"); }\n    c.arg(s);\n    c.status().unwrap();",
        ),
    ];
    for src in cases {
        assert_eq!(eval(&src), vec![false], "{src}");
    }
}

// frob:tests crates/grimble-bind/src/caps/rust_eval.rs::scan
#[test]
fn lookalikes_scripts_named_programs_and_text_are_not_code_eval() {
    let cases = [
        // a local type that happens to be called Engine
        "struct Engine;\nimpl Engine { fn eval(&self, _s: &str) {} }\npub fn go(e: &Engine) { e.eval(\"1\"); }\n".to_owned(),
        // a library load is `ffi`, not `code.eval`
        body("", "", "let _ = unsafe { libloading::Library::new(\"libm.so\") };"),
        // an engine type that names no running method
        body("use rhai::Engine;", "", "let _e = Engine::new();"),
        // a shell running a script file, a flag that is not a command flag, a named program
        body("", "", "std::process::Command::new(\"sh\").arg(\"run.sh\").status().unwrap();"),
        body("", "s: &str", "std::process::Command::new(\"git\").arg(\"-c\").arg(s).status().unwrap();"),
        body("", "", "std::process::Command::new(\"python3\").arg(\"tool.py\").status().unwrap();"),
        body("", "", "std::process::Command::new(\"ls\").status().unwrap();"),
        // text in a string and in a comment
        body(
            "",
            "",
            "// Command::new(\"sh\").arg(\"-c\")\n    let _ = \"std::process::Command::new(\\\"sh\\\").arg(\\\"-c\\\")\";",
        ),
    ];
    for src in cases {
        assert_eq!(eval(&src), Vec::<bool>::new(), "{src}");
    }
}

// frob:tests crates/grimble-bind/src/caps/rust_eval.rs::scan
#[test]
fn a_code_eval_grant_covers_the_uses() {
    let src = body(
        "use rhai::Engine;",
        "e: &Engine, s: &str",
        "let _ = e.eval::<i64>(s);",
    );
    assert_eq!(eval(&src), vec![true]);
    let granted = bind_with(&src, "may code.eval because=\"scripting\";");
    assert!(
        granted
            .findings
            .iter()
            .all(|f| !(f.rule == "CAP001" && f.anchor.contains("code.eval"))),
        "{:?}",
        granted
            .findings
            .iter()
            .map(|f| &f.message)
            .collect::<Vec<_>>()
    );
}
