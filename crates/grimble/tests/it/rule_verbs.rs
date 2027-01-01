//! `rule test`, `rule check`, `rule word list` and `rule fmt` through the grimble command line.

// frob:ticket 01M3ZX7FCFBJSWMTZGCQMW7215

use std::path::Path;

use gob_cli::run_for_test;
use serde_json::Value;

const RULE: &str = r#"rule NOPE001 "danger-call" {
  lang rust
  severity error
  find c: call where c.callee == "danger"
  report c "danger on line {c.line}"
  example fire rust """
    fn b() {
        danger(); //~ error
    }
  """
  example clean rust """
    fn b() {
        safe();
    }
  """
  explain """
    Danger bites.

    ## Remedy
    Call something safe.
  """
}
"#;

fn grimble(dir: &Path, args: &[&str]) -> (i32, Value, String) {
    let (code, out, err) = run_for_test(&grimble::cli(), args, dir);
    (code, serde_json::from_str(&out).unwrap_or(Value::Null), err)
}

fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

// frob:tests crates/gob-product/src/rule_cmd.rs::rule_verbs
#[test]
fn rule_test_prints_a_line_per_example_and_exits_one_on_a_failure() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "rules/NOPE001.grl", RULE);
    let (code, env, err) = grimble(dir.path(), &["rule", "test", "--json"]);
    assert_eq!(code, 0, "{env} {err}");
    assert_eq!(env["data"]["passed"], 2);
    assert_eq!(env["data"]["files"][0]["examples"][0]["status"], "ok");
    let (code, out, _) = run_for_test(&grimble::cli(), &["rule", "test", "--text"], dir.path());
    assert_eq!(code, 0);
    assert!(
        out.contains("NOPE001  fire   ok (1 finding on line 2)"),
        "{out}"
    );
    write(
        dir.path(),
        "rules/NOPE001.grl",
        &RULE.replace("safe();", "danger();"),
    );
    let (code, env, _) = grimble(dir.path(), &["rule", "test", "--json"]);
    assert_eq!(code, 1);
    assert_eq!(env["data"]["failed"], 1);
    assert_eq!(env["data"]["files"][0]["examples"][1]["status"], "fail");
}

// frob:tests crates/gob-product/src/rule_cmd.rs::rule_verbs
#[test]
fn rule_check_json_lists_cost_or_compile_errors_with_codes() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "rules/NOPE001.grl", RULE);
    let (code, env, err) = grimble(dir.path(), &["rule", "check", "--json"]);
    assert_eq!(code, 0, "{env} {err}");
    assert_eq!(env["data"]["files"][0]["rules"][0]["cost"], "per-file");
    write(
        dir.path(),
        "rules/NOPE001.grl",
        &RULE.replace("call", "cal"),
    );
    let (code, env, _) = grimble(dir.path(), &["rule", "check", "--json"]);
    assert_eq!(code, 1);
    assert_eq!(env["data"]["files"][0]["diagnostics"][0]["code"], "GRL001");
}

// frob:ticket 01MB8XKBNYP2J88TFE0ZXK1HVQ
// frob:tests crates/gob-product/src/rule_cmd.rs::rule_verbs
#[test]
fn rule_word_show_returns_the_one_entry() {
    let dir = tempfile::tempdir().unwrap();
    let (code, env, err) = grimble(dir.path(), &["rule", "word", "show", "test", "--json"]);
    assert_eq!(
        (code, env["data"]["entries"][0]["word"].as_str()),
        (0, Some("test")),
        "{env} {err}"
    );
}

// frob:ticket 01MB8XKBNYP2J88TFE0ZXK1HVQ
// frob:tests crates/gob-product/src/rule_cmd.rs::rule_verbs
#[test]
fn rule_word_show_suggests_the_near_word() {
    let dir = tempfile::tempdir().unwrap();
    let (code, env, _) = grimble(dir.path(), &["rule", "word", "show", "tset", "--json"]);
    let message = env["error"]["message"].as_str().unwrap_or_default();
    assert!(
        (code, message.contains("did you mean `test`")) == (2, true),
        "{env}"
    );
}

// frob:ticket 01MB8XKBNYP2J88TFE0ZXK1HVQ
// frob:tests crates/gob-product/src/rule_cmd.rs::rule_verbs
#[test]
fn rule_word_list_lists_every_word() {
    let dir = tempfile::tempdir().unwrap();
    let (code, env, err) = grimble(dir.path(), &["rule", "word", "list", "--json"]);
    let count = env["data"]["entries"].as_array().map_or(0, Vec::len);
    assert!((code, count > 10) == (0, true), "{env} {err}");
}

// frob:ticket 01MB8XKBNYP2J88TFE0ZXK1HVQ
// frob:tests crates/gob-product/src/rule_cmd.rs::rule_verbs
#[test]
fn the_old_rule_words_spelling_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let (code, _, _) = grimble(dir.path(), &["rule", "words", "test", "--json"]);
    assert_eq!(code, 2);
}

// frob:ticket 01MB8XKBNYP2J88TFE0ZXK1HVQ
// frob:tests crates/gob-product/src/rule_cmd.rs::rule_verbs
#[test]
fn the_old_rule_words_remedy_names_the_new_verb() {
    let dir = tempfile::tempdir().unwrap();
    let (_, env, _) = grimble(dir.path(), &["rule", "words", "test", "--json"]);
    let remedy = env["error"]["remedy"].as_str().unwrap_or_default();
    assert!(remedy.contains("rule word"), "{env}");
}

// frob:ticket 01MB8XKBNYP2J88TFE0ZXK1HVQ
// frob:tests crates/gob-product/src/rule_cmd.rs::rule_verbs
#[test]
fn the_old_rule_words_remedy_is_the_copyable_list_command() {
    let dir = tempfile::tempdir().unwrap();
    let (_, env, _) = grimble(dir.path(), &["rule", "words", "test", "--json"]);
    let remedy = env["error"]["remedy"].as_str().unwrap_or_default();
    assert!(remedy.starts_with("grimble rule word list"), "{env}");
}

// frob:ticket 01MB8XKBNYP2J88TFE0ZXK1HVQ
// frob:tests crates/gob-product/src/rule_cmd.rs::rule_verbs
#[test]
fn the_old_rule_words_remedy_also_names_word_show() {
    let dir = tempfile::tempdir().unwrap();
    let (_, env, _) = grimble(dir.path(), &["rule", "words", "test", "--json"]);
    let remedy = env["error"]["remedy"].as_str().unwrap_or_default();
    assert!(remedy.contains("grimble rule word show WORD"), "{env}");
}

// frob:ticket 01M97F90YH211STP5Z6X0N1WMW
// frob:tests crates/gob-product/src/rule_cmd.rs::rule_verbs
#[test]
fn an_unknown_catalog_word_is_a_usage_error_that_says_so() {
    let dir = tempfile::tempdir().unwrap();
    let (code, env, _) = grimble(dir.path(), &["rule", "word", "show", "fs", "--json"]);
    assert_eq!(code, 2, "{env}");
    assert_eq!(env["ok"], false, "{env}");
    let message = env["error"]["message"].as_str().unwrap_or_default();
    assert!(message.contains("unknown catalog word `fs`"), "{env}");
}

// frob:ticket 01M97F905GVZE5BBHXYAC3ESBJ
// frob:tests crates/gob-product/src/rule_cmd.rs::rule_verbs
#[test]
fn rule_why_on_a_built_in_rule_says_it_traces_grl_rules_only() {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "src.rs",
        "fn a() {}
",
    );
    let (code, env, _) = grimble(
        dir.path(),
        &["rule", "why", "PLAN003", "src.rs:1", "--json"],
    );
    assert_eq!(code, 2, "{env}");
    let message = env["error"]["message"].as_str().unwrap_or_default();
    assert!(message.contains("traces GRL rules"), "{env}");
    assert!(message.contains("explain PLAN003"), "{env}");
}

// frob:tests crates/gob-product/src/rule_cmd.rs::rule_verbs
#[test]
fn rule_fmt_check_fails_on_a_messy_file_and_fmt_rewrites_it() {
    let dir = tempfile::tempdir().unwrap();
    let messy = RULE.replace(
        "  lang rust\n  severity error\n",
        "lang rust severity error\n",
    );
    write(dir.path(), "rules/NOPE001.grl", &messy);
    let (code, env, _) = grimble(dir.path(), &["rule", "fmt", "--check", "--json"]);
    assert_eq!(code, 1);
    assert_eq!(env["data"]["rewritten"][0], "rules/NOPE001.grl");
    let (code, env, err) = grimble(dir.path(), &["rule", "fmt", "--json"]);
    assert_eq!(code, 0, "{env} {err}");
    let after = std::fs::read_to_string(dir.path().join("rules/NOPE001.grl")).unwrap();
    assert_ne!(after, messy);
    let (code, _, _) = grimble(dir.path(), &["rule", "fmt", "--check", "--json"]);
    assert_eq!(code, 0);
}

// frob:ticket 01M3ZX7HCQYMTNB9S8ANCZA04W
// frob:tests crates/gob-product/src/rule_cmd.rs::rule_verbs
#[test]
fn rule_new_writes_a_scaffold_whose_only_check_error_is_the_missing_clean_example() {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "src/parse.rs",
        "fn p() {\n    dbg!(tokens.len());\n}\n",
    );
    let args = [
        "rule",
        "new",
        "NOPE001",
        "--from",
        "src/parse.rs:2",
        "--json",
    ];
    let (code, env, err) = grimble(dir.path(), &args);
    assert_eq!(code, 0, "{env} {err}");
    let text = std::fs::read_to_string(dir.path().join("rules/NOPE001.grl")).unwrap();
    assert!(text.contains("find d: `dbg!($$$ARGS)`"), "{text}");
    assert!(
        text.contains("example fire") && text.contains("## Remedy"),
        "{text}"
    );
    let (code, env, _) = grimble(dir.path(), &["rule", "check", "--json"]);
    assert_eq!(code, 1, "{env}");
    let errors: Vec<&str> = env["data"]["files"][0]["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|d| d["severity"] == "error")
        .map(|d| d["code"].as_str().unwrap())
        .collect();
    assert_eq!(errors, ["GRL011"], "{env}");
    let (code, _, err) = grimble(dir.path(), &args);
    assert_eq!(code, 2, "a second run must refuse to overwrite: {err}");
}

// frob:ticket 01M4PT1A52YR3QV6PYSGNC7N38
// frob:tests crates/gob-product/src/rule_cmd.rs::rule_verbs
#[test]
fn rule_why_prints_the_trace_for_a_location_and_exits_zero() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "rules/NOPE001.grl", RULE);
    write(dir.path(), "a.rs", "fn b() {\n    danger();\n}\n");
    let (code, out, err) = run_for_test(
        &grimble::cli(),
        &["rule", "why", "NOPE001", "a.rs:2", "--text"],
        dir.path(),
    );
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("NOPE001 polarity"), "{out}");
    assert!(out.contains("1 candidate at 2:"), "{out}");
}

// frob:ticket 01M963DHJ1HRNWM1K1YCKW15RP
// frob:tests crates/gob-product/src/rule_cmd.rs::rule_verbs
#[test]
fn rule_test_leads_with_the_compile_error_and_its_file_and_line() {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "rules/NOPE001.grl",
        &RULE.replace("find c: call", "find c: cal"),
    );
    let (code, out, err) = run_for_test(&grimble::cli(), &["rule", "test", "--text"], dir.path());
    assert_eq!(code, 1, "{out} {err}");
    let said = format!("{out} {err}");
    assert!(said.contains("did not compile"), "{said}");
    assert!(said.contains("rules/NOPE001.grl:4:"), "{said}");
    assert!(!said.contains("1 example(s) failed"), "{said}");
}

// frob:ticket 01M963DP1FKKQBDBS2TNZ19QJP
// frob:tests crates/gob-plan/src/grl/lexer.rs::Lexer.run
#[test]
fn a_rule_file_with_a_byte_order_mark_compiles() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "rules/NOPE001.grl", &format!("\u{FEFF}{RULE}"));
    let (code, env, err) = grimble(dir.path(), &["rule", "test", "--json"]);
    assert_eq!(code, 0, "{env} {err}");
    assert_eq!(env["data"]["passed"], 2);
}

// frob:ticket 01M973MDV943D07Y7NKH81A7VV
// frob:tests crates/gob-product/src/rule_cmd.rs::rule_verbs
#[test]
fn rule_check_json_carries_the_did_you_mean_help_of_a_diagnostic() {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "rules/NOPE001.grl",
        &RULE.replace("find c: call", "find c: cal"),
    );
    let (_, env, _) = grimble(dir.path(), &["rule", "check", "--json"]);
    let diag = &env["data"]["files"][0]["diagnostics"][0];
    assert_eq!(diag["code"], "GRL001", "{env}");
    assert_eq!(diag["help"][0], "did you mean `call`?", "{env}");
}

// frob:ticket 01M973MDV943D07Y7NKH81A7VV
// frob:tests crates/gob-product/src/rule_cmd.rs::rule_verbs
#[test]
fn rule_check_text_prints_the_help_lines_under_the_diagnostic() {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "rules/NOPE001.grl",
        &RULE.replace("find c: call", "find c: cal"),
    );
    let (_, out, err) = run_for_test(&grimble::cli(), &["rule", "check", "--text"], dir.path());
    let both = format!("{out}{err}");
    assert!(both.contains("= help: did you mean `call`?"), "{both}");
}
