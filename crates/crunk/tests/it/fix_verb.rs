//! `crunk check --fix` end to end over a project with no attached fixes.

// frob:ticket 01M43ATCQVX9A1TJ6A4AE48FDX

use gob_cli::run_for_test;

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

#[test]
fn dry_run_and_real_run_agree_and_leave_unfixable_sites_alone() {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(dir.path().join("crunk.toml"), SPEC).expect("spec");
    std::fs::create_dir_all(dir.path().join("styles/base")).expect("mkdir");
    let css = dir.path().join("styles/base/a.css");
    let body = ".a { margin: 13px; }\n";
    std::fs::write(&css, body).expect("css");
    let cli = crunk::cli();
    let (_, dry, e1) = run_for_test(&cli, &["check", "--fix", "--dry-run", "--json"], dir.path());
    let (_, real, e2) = run_for_test(&cli, &["check", "--fix", "--json"], dir.path());
    let fix_of = |s: &str, e: &str| -> serde_json::Value {
        let env: serde_json::Value =
            serde_json::from_str(s).unwrap_or_else(|err| panic!("{err}: {s} {e}"));
        env["data"]["fix"].clone()
    };
    let (dry, real) = (fix_of(&dry, &e1), fix_of(&real, &e2));
    assert_eq!(dry["dry_run"], true, "{dry}");
    assert_eq!(real["dry_run"], false, "{real}");
    assert_eq!(dry["files"], real["files"]);
    assert_eq!(std::fs::read_to_string(&css).expect("read"), body);
}
