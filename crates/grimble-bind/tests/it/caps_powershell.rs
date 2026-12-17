//! PowerShell capability findings (ticket 01MA0EK0F7MTRYY6PHKJJFRS14): cmdlets, aliases, `$env:`
//! variables and .NET members map to their atoms; `Invoke-Expression` is arbitrary execution no
//! accept parks; a command the scanner cannot map is a required opaque-value finding.

// frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14

use gob_rules::Severity;
use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

fn bind(src: &str, grants: &str) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("src")).unwrap();
    std::fs::create_dir_all(dir.path().join("design")).unwrap();
    std::fs::write(dir.path().join("src/a.ps1"), src).unwrap();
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

/// The CAP001 findings as (severity, required, message).
fn cap001(b: &Binding) -> Vec<(Severity, bool, String)> {
    b.findings
        .iter()
        .filter(|f| f.rule == "CAP001")
        .map(|f| (f.severity, f.required, f.message.clone()))
        .collect()
}

// frob:tests crates/grimble-bind/src/caps.rs::vocab_hits
#[test]
fn each_mapping_is_a_finding_on_its_atom_and_a_grant_covers_it() {
    for (src, atom) in [
        ("Invoke-WebRequest http://x.example\n", "net.connect"),
        ("curl http://x.example\n", "net.connect"),
        ("Remove-Item x\n", "fs.write"),
        ("rm x\n", "fs.write"),
        ("Get-Content f\n", "fs.read"),
        ("$h = $env:HOME\n", "env.read"),
        ("$env:X = '1'\n", "env.write"),
        ("Start-Process notepad\n", "process.spawn"),
        ("git status\n", "process.spawn"),
        ("[IO.File]::ReadAllText('p')\n", "fs.read"),
    ] {
        let m = cap001(&bind(src, ""));
        let tick = format!("`{atom}`");
        // a decided denial: Error, or Unresolved for a warn-level atom (`env.read`)
        assert!(
            m.iter()
                .any(|(s, required, m)| (*s == Severity::Error || *required)
                    && m.contains(&tick)
                    && m.contains("src/a.ps1:1 ps.")),
            "{src}: {m:?}"
        );
        let granted = bind(src, &format!("may {atom} because=\"x\";"));
        assert!(cap001(&granted).is_empty(), "{src}: {:?}", granted.findings);
    }
}

// frob:tests crates/grimble-bind/src/caps.rs::builtin_eval_is_certain
#[test]
fn invoke_expression_is_certain_arbitrary_execution_no_accept_parks() {
    for src in [
        "iex $s\n",
        "Invoke-Expression 'Get-Date'\n",
        "Add-Type -TypeDefinition $c\n",
    ] {
        let m = cap001(&bind(src, ""));
        assert!(
            m.iter().any(|(s, _, m)| *s == Severity::Error
                && m.contains("`code.eval`")
                && m.contains("arbitrary-execution")),
            "{src}: {m:?}"
        );
        let accepted = bind(
            src,
            "accept CAP001 atom=\"code.eval\" at=\"src/a.ps1\" owner=reviewer until=2999-01-01 because=\"x\";",
        );
        assert!(
            !cap001(&accepted).is_empty(),
            "{src}: {:?}",
            accepted.findings
        );
    }
}

// frob:tests crates/grimble-bind/src/caps.rs::spawn_poison_atom
#[test]
fn an_unmappable_command_is_a_required_opaque_value_naming_why() {
    for (src, why) in [
        ("Frob-Widget -x 1\n", "Frob-Widget"),
        ("Get-Date @p\n", "splatted arguments"),
        ("& $tool a\n", "built at run time"),
        ("New-Object -ComObject WScript.Shell\n", "COM object"),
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

// frob:tests crates/grimble-bind/src/caps.rs::spawned_script_languages
#[test]
fn a_spawned_bash_script_carries_its_effects_into_a_powershell_file() {
    let src = "bash -c 'curl http://x.example'\n";
    let m = cap001(&bind(src, "may process.spawn because=\"x\";"));
    assert!(
        m.iter()
            .any(|(s, _, m)| *s == Severity::Error && m.contains("`net.connect`")),
        "{m:?}"
    );
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn a_script_of_known_quiet_commands_and_its_own_functions_is_clean() {
    let src = "function Get-Widget {\n  Write-Host w\n}\nGet-Widget | Where-Object { $_ } | Select-Object -First 1\n$d = Get-Date\n[Math]::Round(1.5)\n";
    let b = bind(src, "");
    assert!(cap001(&b).is_empty(), "{:?}", b.findings);
}
