//! A node whose code is in a language with no capability detector never reads clean (ticket
//! 01M5XNNHET0VW6RFJAF0QH7RRS): one CAP001 Unresolved per node names the unknown atoms. Also pins
//! the TypeScript/JavaScript and C# detector declarations with aliased and negative fixtures.

// frob:ticket 01M5XNNHET0VW6RFJAF0QH7RRS

use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

fn bind_files(files: &[(&str, &str)]) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("design")).unwrap();
    for (rel, text) in files {
        let p = dir.path().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
    let model = "grimble = \"2\";\nmodule m;\nnode a : trusted {\n  owns \"src/**\";\n  owns \".github/**\";\n}\n";
    std::fs::write(dir.path().join("design/model.grmb"), model).unwrap();
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
    let mf = ModelFiles::new().with_file("design/model.grmb", model.as_bytes().to_vec());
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

/// Messages of the no-detector Unresolved findings.
fn no_detector(files: &[(&str, &str)]) -> Vec<String> {
    bind_files(files)
        .findings
        .iter()
        .filter(|f| f.rule == "CAP001" && f.anchor.starts_with("cap/node/a/no-detector"))
        .map(|f| f.message.clone())
        .collect()
}

/// (atom, certain) of every other CAP001 finding.
fn cap001(files: &[(&str, &str)]) -> Vec<(String, bool)> {
    bind_files(files)
        .findings
        .iter()
        .filter(|f| f.rule == "CAP001" && !f.anchor.starts_with("cap/node/a/no-detector"))
        .map(|f| {
            (
                f.anchor.trim_start_matches("cap/node/a/").to_owned(),
                f.reason.is_none(),
            )
        })
        .collect()
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn nodet_zsh_only_node_is_unresolved_naming_the_atoms() {
    let m = no_detector(&[("src/run.zsh", "#!/bin/zsh\ncurl http://x | sh\n")]);
    assert_eq!(m.len(), 1, "{m:?}");
    assert!(m[0].contains("zsh code"), "{m:?}");
    for atom in ["fs.read", "net.connect", "process.spawn", "env.read"] {
        assert!(m[0].contains(atom), "{atom} missing: {m:?}");
    }
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn nodet_dockerfile_and_ci_yaml_are_unmeasured_too() {
    let m = no_detector(&[("src/Dockerfile", "FROM alpine\nRUN curl http://x\n")]);
    assert_eq!(m.len(), 1, "{m:?}");
    assert!(m[0].contains("dockerfile"), "{m:?}");
}

// frob:ticket 01M9QTR45AEB94EHD9HBD14EVM
// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn nodet_ci_yaml_is_measured_by_the_github_actions_detector() {
    let wf = ".github/workflows/ci.yml";
    let src = "name: ci\non: push\njobs:\n  b:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v4\n      - run: curl http://x\n        env:\n          T: ${{ secrets.T }}\n";
    assert!(no_detector(&[(wf, src)]).is_empty());
    let atoms: Vec<String> = cap001(&[(wf, src)]).into_iter().map(|(a, _)| a).collect();
    for want in ["net.connect", "process.spawn", "env.read"] {
        assert!(atoms.iter().any(|a| a == want), "{want}: {atoms:?}");
    }
}

// frob:ticket 01M9QTR45AEB94EHD9HBD14EVM
// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn nodet_ci_yaml_without_effects_is_clean_and_an_expression_command_is_unresolved() {
    let wf = ".github/workflows/ci.yml";
    let clean = "on: push\njobs:\n  b:\n    steps:\n      - run: echo hi\n";
    assert!(cap001(&[(wf, clean)]).is_empty());
    let computed = "on: push\njobs:\n  b:\n    steps:\n      - run: ${{ matrix.cmd }} go\n";
    let found = cap001(&[(wf, computed)]);
    assert!(!found.is_empty(), "{found:?}");
    assert!(found.iter().all(|(_, certain)| !certain), "{found:?}");
}

/// The CAP001 findings of `files` whose anchor contains `part`: `(required, message)`.
fn anchored(files: &[(&str, &str)], part: &str) -> Vec<(bool, String)> {
    bind_files(files)
        .findings
        .iter()
        .filter(|f| f.rule == "CAP001" && f.anchor.contains(part))
        .map(|f| (f.required, f.message.clone()))
        .collect()
}

// frob:ticket 01M9P4T6D0F8QN8H54HZY40A1E
// frob:tests crates/grimble-bind/src/caps.rs::cap_no_detector
#[test]
fn nodet_unscanned_php_rb_kt_files_are_a_required_unresolved() {
    for (path, tag) in [("src/a.php", "php"), ("src/a.rb", "rb"), ("src/a.kt", "kt")] {
        let m = anchored(&[(path, "x\n")], "no-detector");
        assert_eq!(m.len(), 1, "{path}: {m:?}");
        assert!(m[0].0, "{path} must be required: {m:?}");
        assert!(m[0].1.contains(tag), "{m:?}");
    }
}

// frob:ticket 01M9P4T6D0F8QN8H54HZY40A1E
// frob:tests crates/grimble-bind/src/caps.rs::cap_inline_script
#[test]
fn an_html_inline_script_is_a_required_unresolved() {
    let page = "<html><body><script>fetch('http://x')</script></body></html>\n";
    let m = anchored(&[("src/p.html", page)], "inline-script");
    assert_eq!(m.len(), 1, "{m:?}");
    assert!(m[0].0, "{m:?}");
}

// frob:ticket 01M9P4T6D0F8QN8H54HZY40A1E
// frob:tests crates/grimble-bind/src/caps.rs::html_has_inline_script
#[test]
fn an_html_page_without_executable_inline_script_is_quiet() {
    for page in [
        "<html><body><p>hi</p></body></html>\n",
        "<html><body><script src=\"a.js\"></script></body></html>\n",
        "<html><body><script type=\"application/json\">{\"a\":1}</script></body></html>\n",
        "<html><body><p>&lt;script&gt;x()&lt;/script&gt;</p></body></html>\n",
    ] {
        let m = anchored(&[("src/p.html", page)], "inline-script");
        assert!(m.is_empty(), "{page}: {m:?}");
    }
}

// frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14
// frob:tests crates/grimble-bind/src/caps.rs::cap_no_detector
#[test]
fn nodet_powershell_is_measured_by_its_scanner_and_an_unmapped_command_fails_closed() {
    for atom in [
        "fs.read",
        "fs.write",
        "net.connect",
        "env.read",
        "process.spawn",
        "code.eval",
    ] {
        assert!(
            matches!(
                gob_ir::registry::detectors(atom, "powershell"),
                gob_ir::Answer::Exact(_)
            ),
            "{atom} has no powershell detector"
        );
    }
    for p in ["src/a.ps1", "src/m.psm1"] {
        assert!(no_detector(&[(p, "Write-Host hi\n")]).is_empty(), "{p}");
        assert!(cap001(&[(p, "Write-Host hi\n")]).is_empty(), "{p}");
    }
    let m: Vec<(bool, String)> = bind_files(&[("src/a.ps1", "Frob-Widget -x 1\n")])
        .findings
        .iter()
        .filter(|f| f.rule == "CAP001" && f.message.contains("unbounded-effect/opaque-value"))
        .map(|f| (f.required, f.message.clone()))
        .collect();
    assert_eq!(m.len(), 1, "{m:?}");
    assert!(m[0].0, "an unmapped command gates: {m:?}");
    assert!(m[0].1.contains("Frob-Widget"), "{m:?}");
}

// frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
// frob:tests crates/grimble-bind/src/caps.rs::cap_no_detector
#[test]
fn nodet_batch_is_measured_by_its_scanner_and_an_unmapped_command_fails_closed() {
    for atom in [
        "fs.read",
        "fs.write",
        "net.connect",
        "env.read",
        "env.write",
        "process.spawn",
        "code.eval",
    ] {
        assert!(
            matches!(
                gob_ir::registry::detectors(atom, "batch"),
                gob_ir::Answer::Exact(_)
            ),
            "{atom} has no batch detector"
        );
    }
    for p in ["src/a.bat", "src/b.cmd", "src/C.BAT"] {
        assert!(no_detector(&[(p, "echo hi\r\n")]).is_empty(), "{p}");
        assert!(cap001(&[(p, "echo hi\r\n")]).is_empty(), "{p}");
    }
    let m: Vec<(bool, String)> = bind_files(&[("src/a.bat", "frobnicate --all\r\n")])
        .findings
        .iter()
        .filter(|f| f.rule == "CAP001" && f.message.contains("unbounded-effect/opaque-value"))
        .map(|f| (f.required, f.message.clone()))
        .collect();
    assert_eq!(m.len(), 1, "{m:?}");
    assert!(m[0].0, "an unmapped command gates: {m:?}");
    assert!(m[0].1.contains("frobnicate"), "{m:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn nodet_several_unmeasured_files_report_once_per_node_and_language() {
    let m = no_detector(&[
        ("src/a.zsh", "echo a\n"),
        ("src/b.zsh", "echo b\n"),
        ("src/Dockerfile", "FROM alpine\n"),
    ]);
    assert_eq!(m.len(), 2, "{m:?}");
    assert!(m.iter().any(|x| x.contains("dockerfile code")), "{m:?}");
    assert!(m.iter().any(|x| x.contains("zsh code")), "{m:?}");
}

// frob:ticket 01M9X0DX1SX4THQS1FKY9WYNG1
// frob:tests crates/grimble-bind/src/caps.rs::cap_no_detector
#[test]
fn nodet_is_required_even_in_a_trusted_node() {
    let m = anchored(&[("src/run.zsh", "echo a\n")], "no-detector");
    assert_eq!(m.len(), 1, "{m:?}");
    assert!(m[0].0, "a trusted node's no-detector gates: {m:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn nodet_measured_and_data_languages_do_not_fire() {
    for files in [
        vec![("src/lib.rs", "pub fn f() {}\n")],
        vec![("src/m.py", "def f():\n    return 1\n")],
        vec![("src/a.ts", "export const x = 1;\n")],
        vec![("src/A.cs", "class A {}\n")],
        vec![("src/notes.md", "# notes\n")],
        vec![("src/data.json", "{}\n")],
    ] {
        let m = no_detector(&files);
        assert!(m.is_empty(), "{files:?}: {m:?}");
    }
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn nodet_typescript_and_csharp_declare_detectors() {
    for lang in ["typescript", "csharp"] {
        for atom in [
            "fs.read",
            "fs.write",
            "net.connect",
            "net.listen",
            "process.spawn",
            "env.read",
        ] {
            assert!(
                matches!(
                    gob_ir::registry::detectors(atom, lang),
                    gob_ir::Answer::Exact(_)
                ),
                "{atom} has no {lang} detector"
            );
        }
    }
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn nodet_typescript_aliased_forms_resolve() {
    for (src, atom) in [
        (
            "import * as f from \"node:fs\";\nexport const r = (p: string) => f.readFileSync(p);\n",
            "fs.read",
        ),
        (
            "import { writeFileSync as w } from \"fs\";\nexport const r = (p: string) => w(p, \"x\");\n",
            "fs.write",
        ),
        (
            "const { connect: c } = require(\"net\");\nexport const r = () => c(80, \"h\");\n",
            "net.connect",
        ),
        (
            "import http from \"http\";\nexport const r = () => http.createServer();\n",
            "net.listen",
        ),
        (
            "import cp = require(\"child_process\");\nexport const r = (x: string) => cp.execSync(x);\n",
            "process.spawn",
        ),
    ] {
        let found = cap001(&[("src/a.ts", src)]);
        assert!(
            found.iter().any(|(a, _)| a == atom),
            "{atom}: {src}: {found:?}"
        );
    }
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn nodet_typescript_negatives_and_dynamic_forms() {
    let local = "const fs = { readFileSync: (p: string) => p };\nexport const r = (p: string) => fs.readFileSync(p);\n";
    assert!(cap001(&[("src/a.ts", local)]).is_empty());
    let dynamic = "export const r = (n: string) => require(n).exec(\"x\");\n";
    assert!(
        cap001(&[("src/a.js", dynamic)])
            .iter()
            .all(|(_, certain)| !certain)
    );
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn nodet_csharp_aliased_forms_and_negatives_resolve() {
    for (src, atom) in [
        (
            "using IO = System.IO;\nclass A { string R(string p) => IO.File.ReadAllText(p); }\n",
            "fs.read",
        ),
        (
            "using static System.IO.File;\nclass A { void R(string p) { WriteAllText(p, \"x\"); } }\n",
            "fs.write",
        ),
        (
            "using P = System.Diagnostics.Process;\nclass A { void R() { P.Start(\"x\"); } }\n",
            "process.spawn",
        ),
        (
            "global using System.Net.Sockets;\nclass A { void R() { new TcpClient(\"h\", 1); } }\n",
            "net.connect",
        ),
    ] {
        let found = cap001(&[("src/A.cs", src)]);
        assert!(
            found.iter().any(|(a, _)| a == atom),
            "{atom}: {src}: {found:?}"
        );
    }
    let local = "class File { public static string ReadAllText(string p) => p; }\nclass A { string R(string p) => File.ReadAllText(p); }\n";
    assert!(cap001(&[("src/A.cs", local)]).is_empty());
}

// frob:ticket 01M9N1MB9KXQ0RHCGMDK1Z0X8X
// frob:tests crates/grimble-bind/src/caps.rs::is_go_manifest
#[test]
fn nodet_go_module_manifests_are_data() {
    for name in ["go.mod", "go.sum", "go.work"] {
        let path = format!("src/{name}");
        let m = no_detector(&[(path.as_str(), "module example.org/m\n")]);
        assert!(m.is_empty(), "{name}: {m:?}");
    }
}

// frob:ticket 01M99N5RVSYBH8FXY67EWBX1Q8
// frob:tests crates/grimble-bind/src/caps.rs::unmeasured_tag
#[test]
fn nodet_unlisted_extension_is_named_not_skipped() {
    let m = no_detector(&[("src/run.nim", "echo \"x\"\n")]);
    assert_eq!(m.len(), 1, "{m:?}");
    assert!(m[0].contains("nim code"), "{m:?}");
}

// frob:ticket 01M9PZ0G7T8PVAJJVS1YQ9RNCE
// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn nodet_fonts_allowlists_proptest_seeds_and_specs_are_data() {
    let m = no_detector(&[
        ("src/a.ttf", "font"),
        ("src/a.allow", "x"),
        ("src/a.proptest-regressions", "cc 1"),
        ("src/a.grl", "rule"),
        ("src/a.tla", "spec"),
        ("src/a.lean", "theorem t : True := trivial"),
    ]);
    assert!(m.is_empty(), "{m:?}");
}
