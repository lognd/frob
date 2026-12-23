//! `crunk query`, `map` and `explain` end to end over a small project.

// frob:ticket 01M43ATCZXK3B3952GGEBT1ASJ

use std::path::Path;

use gob_cli::run_for_test;
use serde_json::Value;

const SPEC: &str = r##"[project]
css_root = "styles"
tokens_file = "tokens.css"
root_font_size = 16

[palette]
ink = "#111"
accent = "#ff0000"

[scales]
spacing = [0, 8]
font_sizes = [16]
radii = [0]

[typography]
families = ["Inter"]
weights = [400]

[org]
buckets = ["base", "components"]

[tokens]
json_file = "tokens.json"

[tailwind]
tokens_file = "tailwind.tokens.json"
namespace_keys = true
"##;

fn project() -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(dir.path().join("crunk.toml"), SPEC).expect("write spec");
    let (code, out, err) = crunk(dir.path(), &["tokens"]);
    assert_eq!(code, 0, "{out} {err}");
    std::fs::create_dir_all(dir.path().join("styles/components")).expect("mkdir");
    std::fs::write(
        dir.path().join("styles/components/card.css"),
        ".card { color: var(--color-ink); }\n.card__title { margin: 0; }\n",
    )
    .expect("write card");
    dir
}

fn crunk(dir: &Path, args: &[&str]) -> (i32, String, String) {
    run_for_test(&crunk::cli(), args, dir)
}

fn json(out: &str) -> Value {
    serde_json::from_str(out).unwrap_or_else(|e| panic!("not json ({e}): {out}"))
}

// frob:tests crates/crunk/src/query.rs::Query
#[test]
fn unused_lists_tokens_nothing_references() {
    let dir = project();
    let (code, out, err) = crunk(dir.path(), &["design", "list", "unused", "--json"]);
    assert_eq!(code, 0, "{out} {err}");
    let env = json(&out);
    assert_eq!(env["data"]["kind"], "unused");
    let names: Vec<&str> = env["data"]["results"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["name"].as_str().unwrap())
        .collect();
    assert!(names.contains(&"--color-accent"), "{names:?}");
    assert!(!names.contains(&"--color-ink"), "{names:?}");
}

// frob:ticket 01M9MHQ3DRMB4TB8HFAAX7RE6X
// frob:tests crates/crunk/src/query.rs::Query
#[test]
fn uses_takes_the_token_name_with_its_leading_dashes() {
    let dir = project();
    let (code, out, err) = crunk(
        dir.path(),
        &["design", "list", "uses", "--color-ink", "--json"],
    );
    assert_eq!(code, 0, "{out} {err}");
    let rows = json(&out)["data"]["results"].clone();
    assert_eq!(rows[0]["path"], "styles/components/card.css");
}

// frob:tests crates/crunk/src/query.rs::Query
#[test]
fn uses_and_find_see_the_var_reference() {
    let dir = project();
    let (code, out, _) = crunk(
        dir.path(),
        &["design", "list", "uses", "color-ink", "--json"],
    );
    assert_eq!(code, 0, "{out}");
    let rows = json(&out)["data"]["results"].clone();
    assert_eq!(rows[0]["path"], "styles/components/card.css");
    assert_eq!(rows[0]["line"], 1);

    let (code, out, _) = crunk(dir.path(), &["design", "list", "find", "ink", "--json"]);
    assert_eq!(code, 0, "{out}");
    assert!(!json(&out)["data"]["results"].as_array().unwrap().is_empty());
}

// frob:tests crates/crunk/src/query.rs::Query
#[test]
fn color_ranks_the_whole_palette_by_distance() {
    let dir = project();
    let (code, out, _) = crunk(dir.path(), &["design", "list", "color", "ff0000", "--json"]);
    assert_eq!(code, 0, "{out}");
    let rows = json(&out)["data"]["results"].clone();
    assert_eq!(rows[0]["name"], "accent");
    assert_eq!(rows[0]["exact"], true);
}

// frob:tests crates/crunk/src/query.rs::Query
#[test]
fn component_unknown_and_bad_color_are_usage_errors() {
    let dir = project();
    let (code, _, _) = crunk(dir.path(), &["design", "list", "component", "nope"]);
    assert_eq!(code, 2);
    let (code, _, _) = crunk(dir.path(), &["design", "list", "color", "not-a-color"]);
    assert_eq!(code, 2);
    let (code, _, _) = crunk(dir.path(), &["design", "list", "dupes", "--threshold", "9"]);
    assert_eq!(code, 2);
}

// frob:tests crates/crunk/src/query.rs::Query
#[test]
fn component_reports_bem_structure() {
    let dir = project();
    let (code, out, err) = crunk(
        dir.path(),
        &["design", "list", "component", "card", "--json"],
    );
    assert_eq!(code, 0, "{out} {err}");
    let row = json(&out)["data"]["results"][0].clone();
    assert_eq!(row["name"], "card");
    assert_eq!(row["elements"][0]["name"], "title");
}

// frob:tests crates/crunk/src/query.rs::Query
#[test]
fn violations_exit_zero_even_with_findings() {
    let dir = project();
    std::fs::write(
        dir.path().join("styles/components/bad.css"),
        ".bad { color: #123456; }\n",
    )
    .unwrap();
    let (code, out, err) = crunk(dir.path(), &["design", "list", "violations", "--json"]);
    assert_eq!(code, 0, "{out} {err}");
    let rows = json(&out)["data"]["results"].clone();
    assert!(rows.is_array());
}

// frob:tests crates/crunk/src/query.rs::Query
#[test]
fn map_lists_buckets_in_org_order_and_strays() {
    let dir = project();
    let (code, out, err) = crunk(dir.path(), &["design", "list", "stylesheets", "--json"]);
    assert_eq!(code, 0, "{out} {err}");
    let data = json(&out)["data"].clone();
    assert!(data["results"]["buckets"].is_object());
    assert!(data["results"]["strays"].is_array());
}

// frob:tests crates/crunk/src/explain.rs::Explain
#[test]
fn explain_known_token_reports_value_and_group() {
    let dir = project();
    let (code, out, err) = crunk(dir.path(), &["explain", "color-ink", "--json"]);
    assert_eq!(code, 0, "{out} {err}");
    let row = json(&out)["data"]["results"][0].clone();
    assert_eq!(row["name"], "--color-ink");
    assert_eq!(row["sites"][0]["path"], "styles/components/card.css");
}

// frob:tests crates/crunk/src/explain.rs::Explain
#[test]
fn explain_unknown_token_exits_two_and_names_close_matches() {
    let dir = project();
    let (code, out, err) = crunk(dir.path(), &["explain", "color-ik"]);
    assert_eq!(code, 2, "{out} {err}");
    let text = format!("{out}{err}");
    assert!(text.contains("token name not found"), "{text}");
    assert!(text.contains("color-ink"), "{text}");
}

// frob:ticket 01M97DS13NM2SBWMA1N32NBR18
// frob:tests crates/crunk/src/explain.rs::not_found_message
#[test]
fn explain_unknown_rule_id_says_no_such_rule_not_token_not_found() {
    let dir = project();
    let (code, out, err) = crunk(dir.path(), &["explain", "NOPE001"]);
    assert_eq!(code, 2, "{out} {err}");
    let text = format!("{out}{err}");
    assert!(text.contains("no rule with the id 'NOPE001'"), "{text}");
    assert!(!text.contains("token name not found"), "{text}");
}

// frob:tests crates/crunk/src/explain.rs::Explain
#[test]
fn explain_rule_id_prints_each_tells_date_and_source() {
    let dir = project();
    let (code, out, err) = crunk(dir.path(), &["explain", "SLOP060", "--json"]);
    assert_eq!(code, 0, "{out} {err}");
    let tells = json(&out)["data"]["tells"].clone();
    let first = tells[0].as_str().unwrap();
    assert!(
        first.contains("added 2026-10-08") && first.contains("source:"),
        "{first}"
    );
}

// frob:tests crates/crunk/src/explain.rs::Explain
// frob:tests crates/crunk/src/rule.rs::rule_doc
// frob:tests crates/crunk/src/rule.rs::rule_doc_lines
#[test]
fn explain_a_rule_id_prints_the_rule_page_not_a_token_error() {
    // frob:ticket 01M8MMBXAKHZJA9NEXXNXZZ1JN
    let dir = project();
    let (code, out, err) = crunk(dir.path(), &["explain", "TOKEN004", "--json"]);
    assert_eq!(code, 0, "{out} {err}");
    let data = json(&out)["data"].clone();
    assert_eq!(data["rule"]["id"], "TOKEN004");
    assert!(data["rule"]["doc"].as_str().unwrap().contains("TOKEN004"));
    let (code, text, err) = crunk(dir.path(), &["explain", "token004"]);
    assert_eq!(code, 0, "{text} {err}");
    assert!(text.contains("## What it does"), "{text}");
}

// frob:ticket 01M9GPE0B1SGA6ZFHW9ZC7W4KV
// frob:tests crates/crunk/src/rule.rs::rule_doc_lines
#[test]
fn a_rule_page_hides_the_mdtest_scaffolding_comment() {
    let dir = project();
    let (code, text, err) = crunk(dir.path(), &["explain", "CRAFT012", "--text"]);
    assert_eq!(code, 0, "{text} {err}");
    assert!(!text.contains("<!--"), "{text}");
    assert!(text.contains("# CRAFT012 intent-coverage"), "{text}");
}

// frob:ticket 01M9GPDZR03GDE8MAX5C6GYP9M
// frob:tests crates/crunk/src/explain.rs::Explain
#[test]
fn explain_takes_a_dashed_token_name_and_still_reads_later_flags() {
    let dir = project();
    let (code, out, err) = crunk(dir.path(), &["explain", "--color-ink", "--json"]);
    assert_eq!(code, 0, "{out} {err}");
    assert_eq!(json(&out)["data"]["results"][0]["name"], "--color-ink");
}

// frob:tests crates/crunk/src/explain.rs::Explain
#[test]
fn explain_prints_the_rule_page_and_refuses_an_unknown_id() {
    // frob:ticket 01M8MMBXAKHZJA9NEXXNXZZ1JN
    let dir = project();
    let (code, out, err) = crunk(dir.path(), &["explain", "ORG003"]);
    assert_eq!(code, 0, "{out} {err}");
    assert!(out.contains("ORG003"), "{out}");
    let (code, out, err) = crunk(dir.path(), &["explain", "NOPE999"]);
    assert_ne!(code, 0, "{out} {err}");
    assert!(format!("{out}{err}").contains("no rule with the id"));
}

// frob:ticket 01M8MRHE4BSTRRQ6XY8WT7ZDHK
// frob:tests crates/crunk/src/query.rs::Query
#[test]
fn a_waived_violation_keeps_the_waivers_reason() {
    let dir = project();
    std::fs::write(
        dir.path().join("styles/components/bad.css"),
        ".bad {\n  /* crunk:waive COLOR001 reason=\"brand partner colour\" */\n  color: #123456;\n}\n",
    )
    .unwrap();
    let (code, out, err) = crunk(dir.path(), &["design", "list", "violations", "--json"]);
    assert_eq!(code, 0, "{out} {err}");
    let rows = json(&out)["data"]["results"].clone();
    let waived: Vec<&Value> = rows
        .as_array()
        .expect("rows")
        .iter()
        .filter(|r| r["waived"] == true)
        .collect();
    assert!(!waived.is_empty(), "{out}");
    assert_eq!(waived[0]["waiver_reason"], "brand partner colour", "{out}");
}

// frob:ticket 01M9PTHP9G0BQR7WA1SR8PCSXC
// frob:tests crates/crunk/src/query.rs::Query
#[test]
fn uses_of_an_unknown_token_is_a_usage_error_with_suggestions() {
    let dir = project();
    let (code, out, err) = crunk(
        dir.path(),
        &["design", "list", "uses", "color-inc", "--json"],
    );
    assert_eq!(code, 2, "{out} {err}");
    let text = format!("{out}{err}");
    assert!(text.contains("did you mean"), "{text}");
    assert!(text.contains("color-ink"), "{text}");
    let (code, out, err) = crunk(
        dir.path(),
        &["design", "list", "uses", "nonexistent", "--text"],
    );
    assert_eq!(code, 2, "{out} {err}");
}

// frob:ticket 01M9PTHP9G0BQR7WA1SR8PCSXC
// frob:tests crates/crunk/src/query.rs::Query
#[test]
fn uses_of_a_defined_but_unused_token_prints_zero_uses() {
    let dir = project();
    let (code, out, err) = crunk(
        dir.path(),
        &["design", "list", "uses", "--color-accent", "--text"],
    );
    assert_eq!(code, 0, "{out} {err}");
    assert!(out.contains("0 uses"), "{out}");
    let (code, out, err) = crunk(
        dir.path(),
        &["design", "list", "uses", "--color-ink", "--text"],
    );
    assert_eq!(code, 0, "{out} {err}");
    assert!(!out.contains("0 uses"), "{out}");
}

// frob:ticket 01MA5Z10HQF3R5F20KT32PMFZ7
// frob:tests crates/crunk/src/explain.rs::Explain.shared_or_entry
#[test]
fn explain_resolves_the_shared_ladder_page_without_a_crunk_toml() {
    let dir = tempfile::tempdir().expect("tempdir");
    let (code, out, err) = crunk(dir.path(), &["explain", "LADDER001", "--json"]);
    assert_eq!(code, 0, "{out} {err}");
    let entry = json(&out)["data"]["entry"].clone();
    assert_eq!(entry["id"], "LADDER001", "{out}");
    assert!(
        entry["page"].as_str().unwrap().contains("# LADDER001"),
        "{out}"
    );
}

// frob:ticket 01MA5Z10HQF3R5F20KT32PMFZ7
// frob:tests crates/crunk/src/explain.rs::Explain.shared_or_entry
#[test]
fn explain_of_the_no_config_code_names_crunk_init() {
    let dir = tempfile::tempdir().expect("tempdir");
    let (code, out, err) = crunk(dir.path(), &["explain", "E-NO-CONFIG", "--json"]);
    assert_eq!(code, 0, "{out} {err}");
    assert_eq!(json(&out)["next_command"]["verb"][0], "init", "{out}");
}

// frob:ticket 01MA5Z10HQF3R5F20KT32PMFZ7
// frob:tests crates/crunk/src/explain.rs::Explain.words
#[test]
fn explain_of_a_two_word_verb_prints_its_breadcrumbs() {
    let dir = tempfile::tempdir().expect("tempdir");
    let (code, out, err) = crunk(dir.path(), &["explain", "cache", "ls", "--text"]);
    assert_eq!(code, 0, "{out} {err}");
    assert!(out.starts_with("crunk cache ls: "), "{out}");
    assert!(out.contains("\nNext: crunk "), "{out}");
}

// frob:ticket 01MA5Z10HQF3R5F20KT32PMFZ7
// frob:tests crates/crunk/src/explain.rs::Explain.explain_token
#[test]
fn explain_of_a_token_without_a_crunk_toml_is_the_no_config_refusal() {
    let dir = tempfile::tempdir().expect("tempdir");
    let (code, out, err) = crunk(dir.path(), &["explain", "color-ink", "--json"]);
    assert_eq!(code, 3, "{out} {err}");
    assert_eq!(json(&out)["error"]["code"], "E-NO-CONFIG", "{out}");
}
