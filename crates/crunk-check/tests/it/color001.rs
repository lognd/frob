//! COLOR001-002 and CONTRAST001 through `crunk check`: the end-to-end behaviours the rule pages'
//! corpus (`crunk-rules/src/rules/*.md`) cannot express (the pipeline's ingest, exceptions, `[lint]`).

// frob:ticket 01M48FXB2PXX2FBXFKCFWSQYH1
// frob:ticket 01M43ATB4X0B56W8T0G8MQFYVM

use std::path::Path;

use crunk_check::{CheckOptions, run};

/// The default preset as `crunk.toml`.
fn spec() -> &'static str {
    crunk_spec::presets::preset("default").expect("default preset")
}

fn write(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
    std::fs::write(path, text).expect("write");
}

/// Run crunk over one source file of a fresh repository holding the default preset; ORG001 and TOKENS001 are
/// left out because the fixture sheets sit directly under `css_root` and no tokens file is generated, which is not what these tests judge.
fn findings_of(spec_text: &str, rel: &str, source: &str) -> Vec<gob_rules::Finding> {
    let dir = tempfile::tempdir().expect("tempdir");
    write(dir.path(), "crunk.toml", spec_text);
    write(dir.path(), rel, source);
    run(dir.path(), &CheckOptions::default())
        .expect("run")
        .report
        .findings
        .into_iter()
        .filter(|f| {
            !matches!(
                f.rule.as_str(),
                "ORG001"
                    | "TOKENS001"
                    | "EXPORT001"
                    | "CRAFT001"
                    | "CRAFT005"
                    | "CRAFT008"
                    | "CRAFT010"
            )
        })
        .collect()
}

// frob:tests crates/crunk-rules/src/rules/color001.rs::Color001
#[test]
fn the_message_names_the_nearest_palette_token_and_the_distance() {
    let f = findings_of(spec(), "styles/a.css", ".a { color: #1b1b1b; }\n");
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(
        f[0].message.contains("nearest is --color-ink (distance"),
        "{}",
        f[0].message
    );
}

// frob:tests crates/crunk-rules/src/rules/color001.rs::Color001
#[test]
fn off_in_lint_silences_the_rule() {
    let off = format!(
        "{}\n",
        spec().replace("[lint]", "[lint]\nCOLOR001 = \"off\"")
    );
    assert!(findings_of(&off, "styles/a.css", ".a { color: #ff0000; }\n").is_empty());
}

// frob:tests crates/crunk-check/src/product.rs::Crunk
#[test]
fn an_unusable_spec_refuses_the_run_instead_of_passing_it() {
    let dir = tempfile::tempdir().expect("tempdir");
    write(dir.path(), "crunk.toml", "");
    write(dir.path(), "styles/a.css", ".a { color: #ff0000; }\n");
    let refused = run(dir.path(), &CheckOptions::default());
    assert!(matches!(refused, Err(gob_check::CheckError::Config(_))));
}

// frob:tests crates/crunk-rules/src/rules/color001.rs::Color001
#[test]
fn the_finding_is_located_at_the_literal_and_a_waiver_silences_it() {
    let f = findings_of(spec(), "styles/a.css", ".a {\n  color: #1b1b1b;\n}\n");
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].span.is_some(), "COLOR001 is located: {:?}", f[0]);
    let waived = ".a {\n  color: #1b1b1b; /* crunk:waive COLOR001 reason=\"legacy\" */\n}\n";
    assert!(findings_of(spec(), "styles/a.css", waived).is_empty());
}

// frob:ticket 01M96D2ZHW3VDJ5DQM72QVKV13
// frob:tests crates/crunk-check/src/walked.rs::onto_walked
#[test]
fn a_crlf_sheet_locates_findings_exactly_like_its_lf_twin() {
    let lf = ".a {\n  color: #1b1b1b;\n}\n.b {\n  color: #1b1b1c;\n}\n";
    let crlf = lf.replace('\n', "\r\n");
    // Every finding is located (the last one used to lose its line) and its span starts on the
    // literal in the text the sheet holds on disk. The shift for a checkout that normalizes CRLF
    // to LF is covered by the `shifted` unit test.
    let starts = findings_of(spec(), "styles/a.css", &crlf)
        .iter()
        .map(|f| u32::from(f.span.as_ref().expect("located").range.start()) as usize)
        .collect::<Vec<_>>();
    assert_eq!(starts.len(), 2, "{starts:?}");
    for s in starts {
        assert_eq!(&crlf[s..=s], "#", "span starts on the literal at {s}");
    }
    assert_eq!(findings_of(spec(), "styles/a.css", lf).len(), 2);
}

// frob:ticket 01M96D340GVHZPT9MFQ89MSV0S
// frob:tests crates/crunk-check/src/coverage.rs::notes
#[test]
fn the_not_analyzed_html_note_is_gone_when_the_pack_is_on() {
    let dir = tempfile::tempdir().expect("tempdir");
    let on = format!("{}\n[packs]\ncrunk_web = true\n", spec());
    write(dir.path(), "crunk.toml", &on);
    write(
        dir.path(),
        "public/index.html",
        "<html lang=\"en\"><body></body></html>\n",
    );
    let rep = run(dir.path(), &CheckOptions::default()).expect("run");
    let text = format!("{:?}", rep.warnings);
    assert!(!text.contains("enable the pack"), "{text}");
}

// frob:tests crates/crunk-rules/src/rules/color001.rs::Color001
#[test]
fn a_jsx_style_prop_is_ingested_when_jsx_globs_are_set() {
    let spec_text = format!("{}\n[jsx]\nglobs = [\"src/**/*\"]\n", spec());
    let src = "export const A = () => <b style={{ color: \"#123456\" }} />;\n";
    let f = findings_of(&spec_text, "src/A.tsx", src);
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(f[0].rule.as_str(), "COLOR001");
}

// frob:tests crates/crunk-rules/src/rules/color002.rs::Color002
#[test]
fn an_undefined_token_with_the_generated_sheet_present_fires_and_without_it_is_unresolved() {
    let dir = tempfile::tempdir().expect("tempdir");
    write(dir.path(), "crunk.toml", spec());
    write(
        dir.path(),
        "styles/a.css",
        ".a { color: var(--color-nope); }\n",
    );
    let unresolved = run(dir.path(), &CheckOptions::default())
        .expect("run")
        .report
        .findings;
    let hit = unresolved
        .iter()
        .find(|f| f.rule.as_str() == "COLOR002")
        .expect("COLOR002");
    assert_eq!(hit.severity, gob_rules::Severity::Unresolved, "{hit:?}");
    write(dir.path(), "styles/tokens.css", ":root {}\n");
    let fired = run(dir.path(), &CheckOptions::default())
        .expect("run")
        .report
        .findings;
    let hit = fired
        .iter()
        .find(|f| f.rule.as_str() == "COLOR002")
        .expect("COLOR002");
    // COLOR002 is new in this release line, so it reports at warn until the next release.
    assert_eq!(hit.severity, gob_rules::Severity::Error, "{hit:?}");
}

// frob:tests crates/crunk-rules/src/rules/contrast001.rs::Contrast001
#[test]
fn a_failing_role_pair_is_reported_at_the_spec() {
    let bad = spec()
        .replace("ink = \"#1a1a1a\"", "ink = \"#999999\"")
        .replace("paper = \"#fafaf7\"", "paper = \"#ffffff\"");
    let f = findings_of(&bad, "styles/a.css", ".a { padding: 0; }\n");
    let hit = f
        .iter()
        .find(|f| f.rule.as_str() == "CONTRAST001")
        .expect("CONTRAST001");
    assert!(
        hit.message.contains("is below the 4.5 floor"),
        "{}",
        hit.message
    );
}

// frob:ticket 01M4CXR2R5R3FK8RQS1JJB0WF7
// frob:tests crates/crunk-rules/src/rules/contrast001.rs::Contrast001
#[test]
fn a_contrast_failure_only_in_the_cb_safe_mode_names_the_mode() {
    let with_mode = spec().replace(
        "[palette.roles]",
        "[palette.modes.cb-safe]\npaper = \"#2a2a2a\"\n\n[palette.roles]",
    );
    let f = findings_of(&with_mode, "styles/a.css", ".a { padding: 0; }\n");
    let hits: Vec<_> = f
        .iter()
        .filter(|f| f.rule.as_str() == "CONTRAST001")
        .collect();
    // The darkened paper is the background of body and of the three state roles.
    assert_eq!(hits.len(), 4, "{hits:?}");
    for hit in &hits {
        assert!(
            hit.message.contains(" in mode `cb-safe`"),
            "{}",
            hit.message
        );
    }
}

/// A spec-only project: a valid `crunk.toml` and nothing to ingest.
// frob:ticket 01M4DYPH29YAN8DBKAKKCDWQGX
// frob:tests crates/crunk-rules/src/rules/color001.rs::Color001
#[test]
fn a_spec_only_project_gets_a_required_unresolved_from_color001() {
    let dir = tempfile::tempdir().expect("tempdir");
    write(dir.path(), "crunk.toml", spec());
    let report = run(dir.path(), &CheckOptions::default())
        .expect("run")
        .report;
    let hit = report
        .findings
        .iter()
        .find(|f| f.rule.as_str() == "COLOR001")
        .expect("COLOR001 is not silent on a spec-only project");
    assert_eq!(hit.severity, gob_rules::Severity::Unresolved, "{hit:?}");
    assert!(
        hit.message.contains("examined zero subjects"),
        "{}",
        hit.message
    );
}

// frob:ticket 01M5WAN9GG0E1M9PM16B3EMY2Z
// frob:tests crates/crunk-check/src/product.rs::Crunk
#[test]
fn a_rule_new_in_this_release_line_is_no_longer_ramped() {
    let source = ".a { color: #1b1b1b; }\n";
    let ramped = findings_of(spec(), "styles/a.css", source);
    assert_eq!(ramped.len(), 1, "{ramped:?}");
    assert_eq!(ramped[0].severity, gob_rules::Severity::Error);
    assert!(
        !ramped[0].message.contains("0.533.0"),
        "{}",
        ramped[0].message
    );
}

// frob:ticket 01M5WAN9GG0E1M9PM16B3EMY2Z
// frob:tests crates/crunk-check/src/product.rs::Crunk
#[test]
fn rules_ramp_false_leaves_a_new_rule_at_error() {
    let spec_text = format!("{}\n[rules]\nramp = false\n", spec());
    let f = findings_of(&spec_text, "styles/a.css", ".a { color: #1b1b1b; }\n");
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(f[0].severity, gob_rules::Severity::Error, "{f:?}");
}

// frob:ticket 01M96D36GFRFYSVCHCDCZ7B5CR
// frob:tests crates/crunk-rules/src/rules/color001.rs::Color001
#[test]
fn a_dark_palette_literal_is_not_off_palette_and_a_stray_one_is_reported_once() {
    let with_dark = spec().replace(
        "[palette.roles]",
        "[palette.modes.dark]\npaper = \"#101010\"\nink = \"#f0f0f0\"\n\n[palette.roles]",
    );
    let css = ".a { background: #101010; }\n.b { color: #123456; }\n";
    let f = findings_of(&with_dark, "styles/a.css", css);
    let hits: Vec<_> = f.iter().filter(|f| f.rule.as_str() == "COLOR001").collect();
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert!(hits[0].message.contains("#123456"), "{}", hits[0].message);
    assert!(!hits[0].message.contains(" in mode"), "{}", hits[0].message);
}

// frob:ticket 01M9PZBY4CNK8WMJD7Q28CG67Z
// frob:tests crates/crunk-rules/src/rules/color001.rs::Color001
#[test]
fn an_html_style_attribute_is_judged_at_its_byte_offset_in_the_page() {
    let page = "<!doctype html>\n<html lang=\"en\"><body>\n<p STYLE=\"margin:0; color:#123456\">x</p>\n</body></html>\n";
    let f = findings_of(spec(), "public/index.html", page);
    let hits: Vec<_> = f.iter().filter(|f| f.rule.as_str() == "COLOR001").collect();
    assert_eq!(hits.len(), 1, "{f:?}");
    let start = u32::from(hits[0].span.as_ref().expect("located").range.start()) as usize;
    assert_eq!(
        &page[start..start + 7],
        "#123456",
        "span starts on the literal"
    );
}

// frob:ticket 01M9PZBY4CNK8WMJD7Q28CG67Z
// frob:tests crates/crunk-rules/src/rules/color001.rs::Color001
#[test]
fn an_html_style_attribute_with_an_on_palette_value_is_quiet() {
    let on_palette =
        "<p style=\"color:#1a1a1a\">x</p>\n<p style=\"color:var(--color-ink)\">y</p>\n";
    let f = findings_of(spec(), "public/index.html", on_palette);
    assert!(
        f.iter().all(|f| f.rule.as_str() != "COLOR001"),
        "a token reference is not a literal: {f:?}"
    );
}

// frob:ticket 01M9Q60VQFQEZP0SM24XSB73ZT
// frob:tests crates/crunk-rules/src/rules/color001.rs::Color001
#[test]
fn an_html_style_attribute_with_a_waiver_is_quiet() {
    let waived =
        "<p style=\"color:#123456\">x</p> <!-- crunk:waive COLOR001 reason=\"legacy\" -->\n";
    let f = findings_of(spec(), "public/index.html", waived);
    assert!(f.iter().all(|f| f.rule.as_str() != "COLOR001"), "{f:?}");
}

// frob:ticket 01M9KRRJ6BN7RYQN5Y8BHF1DG2
// frob:tests crates/crunk-ingest/src/parse.rs::parse_html_source
#[test]
fn an_html_style_block_is_judged_at_its_byte_offset_in_the_page() {
    let page = "<!doctype html>\n<html lang=\"en\"><head>\n<style>.x{color:#123456;margin:7px}</style>\n</head><body></body></html>\n";
    let f = findings_of(spec(), "public/index.html", page);
    let hits: Vec<_> = f.iter().filter(|f| f.rule.as_str() == "COLOR001").collect();
    assert_eq!(hits.len(), 1, "{f:?}");
    assert!(f.iter().any(|f| f.rule.as_str() == "SPACE001"), "{f:?}");
    // Negative twin: an on-palette literal in the block is quiet.
    let quiet = page.replace("#123456", "#1a1a1a");
    let f = findings_of(spec(), "public/index.html", &quiet);
    assert!(f.iter().all(|f| f.rule.as_str() != "COLOR001"), "{f:?}");
}
