//! The crunk-web pack runs under `crunk check`: planted violations fire, `--only` takes an id or
//! a prefix, a name that selects nothing is an error, and the pack-off remedy is named.

// frob:ticket 01M963JYKB76RNZQQGJC8B7T1C

use std::path::Path;

use crunk_check::{CheckOptions, run};

fn spec(pack: bool) -> String {
    let base = crunk_spec::presets::preset("default").expect("default preset");
    if pack {
        format!("{base}\n[packs]\ncrunk_web = true\n")
    } else {
        base.to_owned()
    }
}

fn write(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
    std::fs::write(path, text).expect("write");
}

/// A project with the planted violations: an `<img>` without alt, an `<html>` without lang and an
/// `<iframe>` without a title.
fn planted(pack: bool) -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    write(dir.path(), "crunk.toml", &spec(pack));
    write(
        dir.path(),
        "public/index.html",
        "<html><body><img src=\"a.png\"><iframe src=\"x\"></iframe></body></html>\n",
    );
    dir
}

fn ids(root: &Path, only: &[&str]) -> Result<Vec<String>, String> {
    let options = CheckOptions {
        only: only.iter().map(|s| (*s).to_owned()).collect(),
        ..CheckOptions::default()
    };
    run(root, &options)
        .map(|r| {
            let mut ids: Vec<String> = r
                .report
                .findings
                .iter()
                .map(|f| f.rule.as_str().to_owned())
                .collect();
            ids.sort();
            ids.dedup();
            ids
        })
        .map_err(|e| e.to_string())
}

// frob:tests crates/crunk-check/src/web_pack.rs::external
#[test]
fn planted_pack_violations_fire_when_the_pack_is_on() {
    let dir = planted(true);
    let got = ids(dir.path(), &["A11Y"]).expect("run");
    for want in ["A11Y101", "A11Y102", "A11Y103"] {
        assert!(got.iter().any(|g| g == want), "{want} missing from {got:?}");
    }
}

// frob:tests crates/crunk-check/src/web_pack.rs::external
#[test]
fn the_pack_is_silent_when_it_is_off() {
    let dir = planted(false);
    let got = ids(dir.path(), &[]).expect("run");
    assert!(!got.iter().any(|g| g.starts_with("A11Y10")), "{got:?}");
}

// frob:tests crates/crunk-check/src/select.rs::normalize
#[test]
fn only_takes_an_exact_id_and_an_id_prefix() {
    let dir = planted(true);
    assert_eq!(ids(dir.path(), &["A11Y101"]).expect("id"), ["A11Y101"]);
    let prefix = ids(dir.path(), &["A11Y10"]).expect("prefix");
    assert!(prefix.len() >= 3 && prefix.iter().all(|i| i.starts_with("A11Y10")));
}

// frob:tests crates/crunk-check/src/select.rs::normalize
#[test]
fn an_unknown_or_empty_only_is_an_error_with_close_matches() {
    let dir = planted(true);
    let err = ids(dir.path(), &["NOSUCH999"]).expect_err("unknown");
    assert!(err.contains("NOSUCH999"), "{err}");
    let near = ids(dir.path(), &["A11Y999"]).expect_err("near miss");
    assert!(
        near.contains("close matches") && near.contains("A11Y101"),
        "{near}"
    );
    let empty = ids(dir.path(), &[" "]).expect_err("empty");
    assert!(empty.contains("empty"), "{empty}");
}

// frob:tests crates/crunk-check/src/web_pack.rs::refusal
#[test]
fn a_pack_rule_while_the_pack_is_off_is_refused_with_the_remedy() {
    let dir = planted(false);
    let err = ids(dir.path(), &["A11Y101"]).expect_err("pack off");
    assert!(err.contains("crunk_web = true"), "{err}");
}

// frob:tests crates/crunk-check/src/web_pack.rs::external
// frob:tests crates/crunk-check/src/coverage.rs::notes
#[test]
fn an_oversized_file_is_reported_not_analyzed_and_not_judged() {
    let dir = tempfile::tempdir().expect("tempdir");
    write(dir.path(), "crunk.toml", &spec(true));
    let filler = "<p>x</p>".repeat(crunk_check::web_pack_limit() / 8 + 1);
    write(
        dir.path(),
        "public/big.html",
        &format!("<html lang=\"en\"><body><img src=\"b.png\">{filler}</body></html>\n"),
    );
    let r = run(dir.path(), &CheckOptions::default()).expect("run");
    assert!(
        r.report
            .warnings
            .iter()
            .any(|w| w.contains("not analyzed") && w.contains("big.html")),
        "{:?}",
        r.report.warnings
    );
    assert!(
        !r.report
            .findings
            .iter()
            .any(|f| f.rule.as_str() == "A11Y101"),
        "oversized file was judged"
    );
}

// frob:tests crates/crunk-check/src/web_pack.rs::external
#[test]
fn malformed_and_deeply_nested_markup_does_not_panic() {
    let dir = planted(true);
    let deep = "<div>".repeat(2000);
    write(
        dir.path(),
        "public/deep.html",
        &format!("<html lang=\"en\">{deep}<img"),
    );
    write(dir.path(), "public/junk.html", "<<<>>>&&&<a href=\"");
    assert!(run(dir.path(), &CheckOptions::default()).is_ok());
}

// frob:ticket 01M96D32GDPJXKRH3Y1D1PJXCB
// frob:tests crates/crunk-spec/src/catalog.rs::is_family
#[test]
fn lint_accepts_pack_families_and_ids_and_turns_them_off() {
    let dir = planted(true);
    let toml = spec(true).replacen(
        "[lint]\n",
        "[lint]\nA11Y = \"off\"\nSEO101 = \"off\"\nWEBPERF = \"off\"\nLAUNCH = \"off\"\n",
        1,
    );
    write(dir.path(), "crunk.toml", &toml);
    let got = ids(dir.path(), &[]).expect("a pack family in [lint] is valid");
    assert!(!got.iter().any(|g| g.starts_with("A11Y10")), "{got:?}");
}

// frob:ticket 01M96D32GDPJXKRH3Y1D1PJXCB
// frob:tests crates/crunk-check/src/select.rs::known
#[test]
fn a_bad_lint_key_does_not_make_only_claim_the_pack_is_off() {
    let dir = planted(true);
    let toml = spec(true).replacen("[lint]\n", "[lint]\nNOPE999 = \"off\"\n", 1);
    write(dir.path(), "crunk.toml", &toml);
    match ids(dir.path(), &["A11Y101"]) {
        Ok(got) => assert_eq!(got, ["A11Y101"]),
        Err(e) => assert!(
            !e.contains("pack is off") && !e.contains("crunk_web"),
            "{e}"
        ),
    }
}

// frob:ticket 01M96D32GDPJXKRH3Y1D1PJXCB
// frob:tests crates/crunk-rules/src/waiver.rs::covered_region
#[test]
fn a_preceding_comment_waives_an_html_element_and_a_font_face() {
    let dir = planted(true);
    write(
        dir.path(),
        "public/index.html",
        "<html lang=\"en\"><body>\n<!-- crunk:waive A11Y101 reason=\"decorative\" -->\n<img src=\"a.png\" width=\"1\" height=\"1\" loading=\"lazy\">\n</body></html>\n",
    );
    let got = ids(dir.path(), &["A11Y101"]).expect("run");
    assert!(got.is_empty(), "{got:?}");
    write(
        dir.path(),
        "styles/fonts.css",
        "/* crunk:waive WEBPERF108 reason=\"system fallback\" */\n@font-face {\n  font-family: X;\n  src: url(x.woff2);\n}\n",
    );
    let got = ids(dir.path(), &["WEBPERF108"]).expect("run");
    assert!(got.is_empty(), "{got:?}");
}

// frob:ticket 01M9PTHN6M57STGKYZ7E8MVYKV
// frob:tests crates/crunk-rules/src/waiver.rs::covered_region
#[test]
fn a_trailing_comment_waives_the_html_element_on_its_line_and_no_other() {
    let dir = planted(true);
    let img = "<img src=\"y.webp\" width=\"1\" height=\"1\" loading=\"lazy\">";
    write(
        dir.path(),
        "public/index.html",
        &format!(
            "<html lang=\"en\"><body>\n{img} <!-- crunk:waive A11Y101 reason=\"trailing\" -->\n</body></html>\n"
        ),
    );
    let got = ids(dir.path(), &["A11Y101"]).expect("run");
    assert!(got.is_empty(), "{got:?}");
    // Negative twin: the same comment on an unrelated line, away from the element, waives nothing
    // of that element.
    write(
        dir.path(),
        "public/index.html",
        &format!(
            "<html lang=\"en\"><body>\n<p>x</p> <!-- crunk:waive A11Y101 reason=\"trailing\" -->\n\n{img}\n</body></html>\n"
        ),
    );
    let got = ids(dir.path(), &["A11Y101"]).expect("run");
    assert_eq!(got, vec!["A11Y101".to_owned()], "{got:?}");
}

/// `(rule, file)` of every finding of `root`'s run, sorted.
fn fired(root: &Path) -> Vec<(String, String)> {
    let r = run(root, &CheckOptions::default()).expect("run");
    let mut out: Vec<(String, String)> = r
        .report
        .findings
        .iter()
        .filter_map(|f| {
            let span = f.span?;
            let path = r.report.files.path(span.file)?;
            Some((f.rule.as_str().to_owned(), path.to_owned()))
        })
        .collect();
    out.sort();
    out
}

// frob:ticket 01M9BTVBHG70DQPF352AKXS2N8
// frob:tests crates/crunk-check/src/web_pack.rs::external
#[test]
fn a_scene_documents_missing_alt_is_reported_once_by_the_scene_rule() {
    let dir = planted(true);
    write(
        dir.path(),
        "design/scenes/home.scene.html",
        "<div data-id=\"root\"><img data-id=\"hero\" src=\"a.png\"></div>\n",
    );
    let got = fired(dir.path());
    let scene = "design/scenes/home.scene.html".to_owned();
    assert!(
        got.contains(&("CRAFT009".to_owned(), scene.clone())),
        "{got:?}"
    );
    assert!(
        !got.iter().any(|(r, f)| r == "A11Y101" && *f == scene),
        "the pack judged the scene document: {got:?}"
    );
}

// frob:ticket 01M9BTVBHG70DQPF352AKXS2N8
// frob:tests crates/crunk-check/src/web_pack.rs::external
#[test]
fn a_page_next_to_a_scene_document_is_still_judged_by_the_pack() {
    let dir = planted(true);
    write(
        dir.path(),
        "design/scenes/home.scene.html",
        "<div data-id=\"root\"></div>\n",
    );
    let got = fired(dir.path());
    assert!(
        got.contains(&("A11Y101".to_owned(), "public/index.html".to_owned())),
        "{got:?}"
    );
}

// frob:ticket 01M9PZC4B81QHTEW804AB30XF5
// frob:tests crates/crunk-check/src/web_pack.rs::external
#[test]
fn the_security_rules_fire_on_a_risky_page_and_stay_quiet_on_a_safe_one() {
    let dir = planted(true);
    write(
        dir.path(),
        "public/index.html",
        "<html lang=\"en\"><body>\n<a href=\"javascript:void(0)\">x</a>\n<a href=\"https://e.com\" target=\"_blank\">y</a>\n<script src=\"http://cdn.example.com/a.js\"></script>\n<button onclick=\"go()\">z</button>\n</body></html>\n",
    );
    let got = ids(dir.path(), &["LAUNCH"]).expect("run");
    for want in ["LAUNCH105", "LAUNCH106", "LAUNCH107", "LAUNCH108"] {
        assert!(got.iter().any(|g| g == want), "{want} missing from {got:?}");
    }
    write(
        dir.path(),
        "public/index.html",
        "<html lang=\"en\"><body>\n<a href=\"/x\">x</a>\n<a href=\"https://e.com\" target=\"_blank\" rel=\"noopener noreferrer\">y</a>\n<script src=\"https://cdn.example.com/a.js\"></script>\n<button id=\"b\">z</button>\n</body></html>\n",
    );
    let got = ids(
        dir.path(),
        &["LAUNCH105", "LAUNCH106", "LAUNCH107", "LAUNCH108"],
    )
    .expect("run");
    assert!(got.is_empty(), "{got:?}");
}

// frob:ticket 01M9PTHMMR312WJ9QRJ3YQ0JKP
// frob:tests crates/crunk-check/src/web_pack.rs::external
#[test]
fn a_style_block_in_html_is_judged_by_the_pack_and_the_css_rules() {
    let dir = planted(true);
    let page = "<html lang=\"en\"><head>\n<style>.x{color:#123456;margin:7px}@font-face{font-family:Y;src:url(y.woff2)}</style>\n</head><body><p style=\"margin:7px;color:#654321\">x</p></body></html>\n";
    write(dir.path(), "public/inline.html", page);
    let got = ids(dir.path(), &["WEBPERF108", "COLOR001", "SPACE001"]).expect("run");
    assert_eq!(got, ["COLOR001", "SPACE001", "WEBPERF108"], "{got:?}");
    // Negative twin: a font-display in the block quiets WEBPERF108 only.
    let ok = page.replace("src:url(y.woff2)", "src:url(y.woff2);font-display:swap");
    write(dir.path(), "public/inline.html", &ok);
    let got = ids(dir.path(), &["WEBPERF108", "COLOR001"]).expect("run");
    assert_eq!(got, ["COLOR001"], "{got:?}");
}
