//! `crunk export css|tailwind|uss|csharp|figma-variables` end to end: print, `--out`, and the unknown target.

// frob:ticket 01M5XCVMQBQWARH7HT8RYHA0KY

use std::path::Path;

use gob_cli::run_for_test;
use serde_json::Value;

const SPEC: &str = r##"[project]
css_root = "styles"
tokens_file = "tokens.css"
root_font_size = 16

[palette]
ink = "#111"

[scales]
spacing = [0, 8]
font_sizes = [16]
radii = [0]

[typography]
families = ["Inter"]
weights = [400]

[org]
buckets = ["base"]
"##;

fn project() -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(dir.path().join("crunk.toml"), SPEC).expect("write spec");
    dir
}

fn crunk(dir: &Path, args: &[&str]) -> (i32, String, String) {
    run_for_test(&crunk::cli(), args, dir)
}

// frob:tests crates/crunk/src/export.rs::ExportUss
#[test]
fn export_uss_prints_the_sheet_and_exits_zero() {
    let dir = project();
    let (code, out, err) = crunk(dir.path(), &["export", "uss", "--json"]);
    assert_eq!(code, 0, "{out} {err}");
    let env: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(env["data"]["target"], "uss");
    assert!(env["data"]["content"].as_str().unwrap().contains(":root"));
    let (_, via_tokens, _) = crunk(dir.path(), &["tokens", "--target", "uss", "--json"]);
    let via: Value = serde_json::from_str(&via_tokens).unwrap();
    assert_eq!(via["data"]["content"], env["data"]["content"]);
}

// frob:tests crates/crunk/src/export.rs::ExportCss
// frob:tests crates/crunk/src/export.rs::ExportTailwind
// frob:tests crates/crunk/src/export.rs::ExportCsharp
#[test]
fn every_target_verb_renders_and_out_writes_the_file() {
    let dir = project();
    for target in ["css", "tailwind", "csharp"] {
        let (code, out, err) = crunk(dir.path(), &["export", target, "--json"]);
        assert_eq!(code, 0, "{target}: {out} {err}");
    }
    let (code, out, _) = crunk(dir.path(), &["export", "uss", "--out", "t.uss", "--json"]);
    assert_eq!(code, 0, "{out}");
    assert!(dir.path().join("t.uss").is_file());
}

// frob:tests crates/crunk/src/export.rs::ExportFigmaVariables
#[test]
fn export_figma_variables_prints_json_and_matches_tokens_target() {
    let dir = project();
    let (code, out, err) = crunk(dir.path(), &["export", "figma-variables", "--json"]);
    assert_eq!(code, 0, "{out} {err}");
    let env: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(env["data"]["target"], "figma-variables");
    let content = env["data"]["content"].as_str().unwrap();
    serde_json::from_str::<Value>(content).expect("figma export is JSON");
    let (_, via_tokens, _) = crunk(
        dir.path(),
        &["tokens", "--target", "figma-variables", "--json"],
    );
    let via: Value = serde_json::from_str(&via_tokens).unwrap();
    assert_eq!(via["data"]["content"], env["data"]["content"]);
    let (code, out, _) = crunk(
        dir.path(),
        &["export", "figma-variables", "--out", "f.json", "--json"],
    );
    assert_eq!(code, 0, "{out}");
    assert!(dir.path().join("f.json").is_file());
}

// frob:tests crates/crunk/src/export.rs::ExportUss
#[test]
fn an_unknown_target_exits_two_naming_the_valid_targets() {
    let dir = project();
    let (code, out, err) = crunk(dir.path(), &["export", "bogus"]);
    assert_eq!(code, 2, "{out} {err}");
    let text = format!("{out}{err}");
    for t in ["css", "tailwind", "uss", "csharp", "dtcg"] {
        assert!(text.contains(t), "missing {t}: {text}");
    }
}

fn assert_escape_refused(code: i32, out: &str, err: &str) {
    assert_ne!(code, 0, "{out} {err}");
    assert!(
        out.contains("E-OUT-ESCAPE") || err.contains("E-OUT-ESCAPE"),
        "{out} {err}"
    );
}

// frob:tests crates/crunk/src/export.rs::confined_out
#[test]
fn out_that_climbs_with_dotdot_is_refused_and_writes_nothing() {
    let dir = project();
    let nested = dir.path().join("sub");
    std::fs::create_dir(&nested).unwrap();
    let (code, out, err) = crunk(&nested, &["export", "css", "--out", "../up.css", "--json"]);
    assert_escape_refused(code, &out, &err);
    assert!(!dir.path().join("up.css").exists());
}

// frob:tests crates/crunk/src/dtcg.rs::ExportDtcg
#[test]
fn export_dtcg_refuses_an_out_that_climbs_and_writes_nothing() {
    let dir = project();
    let nested = dir.path().join("sub");
    std::fs::create_dir(&nested).unwrap();
    let (code, out, err) = crunk(&nested, &["export", "dtcg", "--out", "../x.json", "--json"]);
    assert_escape_refused(code, &out, &err);
    assert!(!dir.path().join("x.json").exists());
}

// frob:tests crates/crunk/src/export.rs::confined_out
#[test]
fn an_absolute_out_outside_the_project_is_refused() {
    let dir = project();
    let outside = tempfile::tempdir().expect("tempdir");
    let target = outside.path().join("t.css");
    let arg = gob_path::forward_slashes(&target);
    let (code, out, err) = crunk(dir.path(), &["export", "css", "--out", &arg, "--json"]);
    assert_escape_refused(code, &out, &err);
    assert!(!target.exists());
}

// frob:tests crates/crunk/src/export.rs::confined_out
#[test]
fn an_out_through_a_symlinked_directory_is_refused() {
    let dir = project();
    let outside = tempfile::tempdir().expect("tempdir");
    let link = dir.path().join("link");
    #[cfg(windows)]
    let made = std::os::windows::fs::symlink_dir(outside.path(), &link);
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(outside.path(), &link);
    if made.is_err() {
        // Creating a link needs a privilege some machines withhold; nothing to test then.
        return;
    }
    let (code, out, err) = crunk(
        dir.path(),
        &["export", "css", "--out", "link/t.css", "--json"],
    );
    assert_escape_refused(code, &out, &err);
    assert!(!outside.path().join("t.css").exists());
}
