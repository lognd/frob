//! Batch (cmd.exe) capability findings (ticket 01MA1338J7JJFF79BJ63K9ATQF): commands,
//! redirections and `%var%` reads map to their atoms; a nested `cmd /c` or `powershell -Command`
//! script carries its effects; a command the scanner cannot map is a required opaque-value
//! finding, and a nested script it cannot read is arbitrary execution no accept parks.

// frob:ticket 01MA1338J7JJFF79BJ63K9ATQF

use gob_rules::Severity;
use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

/// Binds one script at `src/<name>` owned by node `a` with `grants`.
fn bind_as(name: &str, src: &str, grants: &str) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("src")).unwrap();
    std::fs::create_dir_all(dir.path().join("design")).unwrap();
    std::fs::write(dir.path().join("src").join(name), src).unwrap();
    let model = format!(
        "grimble = \"2\";\nmodule m;\nnode a : trusted {{\n  owns \"src/**\";\n  {grants}\n}}\n"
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

fn bind(src: &str, grants: &str) -> Binding {
    bind_as("a.bat", src, grants)
}

/// The CAP001 findings as (severity, required, message).
fn cap001(b: &Binding) -> Vec<(Severity, bool, String)> {
    b.findings
        .iter()
        .filter(|f| f.rule == "CAP001")
        .map(|f| (f.severity, f.required, f.message.clone()))
        .collect()
}

/// True when a decided denial of `atom` (Error, or required for a warn-level atom) names `site`.
fn denies(m: &[(Severity, bool, String)], atom: &str, site: &str) -> bool {
    let tick = format!("`{atom}`");
    m.iter().any(|(s, required, m)| {
        (*s == Severity::Error || *required) && m.contains(&tick) && m.contains(site)
    })
}

// frob:tests crates/grimble-bind/src/caps.rs::vocab_hits
#[test]
fn each_mapping_is_a_finding_on_its_atom_and_a_grant_covers_it() {
    for (src, atom) in [
        ("curl -o x https://x.example\r\n", "net.connect"),
        ("ping -n 1 host\r\n", "net.connect"),
        ("net use Z: \\\\srv\\share\r\n", "net.connect"),
        ("del /q x\r\n", "fs.write"),
        ("rmdir /s /q build\r\n", "fs.write"),
        ("echo hi > out.txt\r\n", "fs.write"),
        ("reg add HKCU\\Software\\X /v a /d 1\r\n", "fs.write"),
        ("type notes.txt\r\n", "fs.read"),
        ("reg query HKLM\\Software\\X\r\n", "fs.read"),
        ("echo %USERPROFILE%\r\n", "env.read"),
        ("set X=1\r\n", "env.write"),
        ("setx X 1\r\n", "env.write"),
        ("start \"\" app.exe\r\n", "process.spawn"),
        ("git status\r\n", "process.spawn"),
        (
            "for /f %%a in ('hostname') do echo %%a\r\n",
            "process.spawn",
        ),
    ] {
        let m = cap001(&bind(src, ""));
        assert!(denies(&m, atom, "src/a.bat:1 bat."), "{src}: {m:?}");
        let granted = bind(src, &format!("may {atom} because=\"x\";"));
        assert!(cap001(&granted).is_empty(), "{src}: {:?}", granted.findings);
    }
}

// frob:tests crates/grimble-bind/src/caps.rs::vocab_hits
#[test]
fn a_cmd_file_is_scanned_like_a_bat_file() {
    let m = cap001(&bind_as("setup.CMD", "copy a b\r\n", ""));
    assert!(denies(&m, "fs.write", "bat.copy"), "{m:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::spawn_poison_atom
#[test]
fn an_unmappable_command_is_a_required_opaque_value_naming_why() {
    for (src, why) in [
        ("frobnicate --all\r\n", "frobnicate"),
        ("%TOOL% build\r\n", "built at run time"),
        (
            "setlocal enabledelayedexpansion\r\n!TOOL! x\r\n",
            "delayed expansion",
        ),
        ("call %TARGET%\r\n", "built at run time"),
        ("call set X=%%Y%%\r\n", "re-expands"),
        ("reg %OP% HKLM\\x\r\n", "reg subcommand"),
        ("if exist x\r\n", "does not read"),
    ] {
        let m = cap001(&bind(src, "may process.spawn because=\"x\";"));
        assert!(
            m.iter().any(|(_, required, m)| *required
                && m.contains("`unbounded-effect/opaque-value`")
                && m.contains(why)),
            "{src}: {m:?}"
        );
    }
}

// frob:tests crates/grimble-bind/src/caps.rs::builtin_eval_is_certain
#[test]
fn an_unreadable_nested_script_is_arbitrary_execution_no_accept_parks() {
    for (src, why) in [
        ("cmd /c %SCRIPT%\r\n", "built at run time"),
        ("powershell -EncodedCommand SQBFAFgA\r\n", "-EncodedCommand"),
        ("powershell -Command \"iex $s\"\r\n", "Invoke-Expression"),
        ("for /f %%a in ('%TOOL%') do echo\r\n", "built at run time"),
    ] {
        let m = cap001(&bind(src, "may process.spawn because=\"x\";"));
        assert!(
            m.iter().any(|(s, _, m)| *s == Severity::Error
                && m.contains("`code.eval`")
                && m.contains("arbitrary-execution")
                && m.contains(why)),
            "{src}: {m:?}"
        );
        let accepted = bind(
            src,
            "may process.spawn because=\"x\";\n  accept CAP001 atom=\"code.eval\" at=\"src/a.bat\" owner=reviewer until=2999-01-01 because=\"x\";",
        );
        assert!(
            cap001(&accepted)
                .iter()
                .any(|(_, _, m)| m.contains("`code.eval`")),
            "{src}: {:?}",
            accepted.findings
        );
    }
}

// frob:tests crates/grimble-bind/src/caps.rs::spawned_script_languages
#[test]
fn nested_shell_scripts_carry_their_effects_into_a_batch_file() {
    for (src, atom, path) in [
        ("cmd /c \"del x\"\r\n", "fs.write", "bat.del"),
        (
            "powershell -NoProfile -Command \"Remove-Item x\"\r\n",
            "fs.write",
            "ps.Remove-Item",
        ),
        (
            "bash -c \"curl http://x.example\"\r\n",
            "net.connect",
            "sh.curl",
        ),
    ] {
        let m = cap001(&bind(src, "may process.spawn because=\"x\";"));
        assert!(denies(&m, atom, path), "{src}: {m:?}");
        assert!(
            !m.iter().any(|(_, _, m)| m.contains("arbitrary-execution")),
            "{src}: {m:?}"
        );
    }
}

// frob:tests crates/grimble-bind/src/caps.rs::spawned_script_languages
#[test]
fn a_cmd_script_spawned_from_powershell_is_read_by_the_batch_scanner() {
    let src = "cmd /c 'del x'\n";
    let b = bind_as("a.ps1", src, "may process.spawn because=\"x\";");
    let m = cap001(&b);
    assert!(denies(&m, "fs.write", "bat.del"), "{m:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn a_script_of_quiet_commands_and_its_own_labels_is_clean() {
    let src = "@echo off\r\nsetlocal\r\ncall :main\r\ngoto :eof\r\n:main\r\necho %~dp0 %1 %ERRORLEVEL% >nul 2>&1\r\nif errorlevel 1 exit /b 1\r\nfor /l %%i in (1,1,3) do echo %%i\r\nendlocal\r\nexit /b 0\r\n";
    let b = bind(src, "");
    assert!(cap001(&b).is_empty(), "{:?}", b.findings);
}
