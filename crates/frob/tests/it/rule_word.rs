//! `frob rule words`, the old spelling of `rule word list` and `rule word show WORD`, is refused with a copyable remedy.

// frob:ticket 01MB8XKBNYP2J88TFE0ZXK1HVQ

use gob_cli::run_for_test;

/// The refusal's remedy text for `frob rule words test`.
fn old_spelling_remedy() -> String {
    let dir = tempfile::tempdir().unwrap();
    let (code, out, _) = run_for_test(
        &frob_cli::cli(),
        &["rule", "words", "test", "--json"],
        dir.path(),
    );
    assert_eq!(code, 2, "{out}");
    let env: serde_json::Value = serde_json::from_str(&out).unwrap_or_default();
    env["error"]["remedy"]
        .as_str()
        .unwrap_or_default()
        .to_owned()
}

// frob:tests crates/gob-product/src/rule_cmd.rs::rule_verbs
#[test]
fn the_old_rule_words_remedy_is_the_copyable_list_command() {
    assert!(old_spelling_remedy().starts_with("frob rule word list"));
}

// frob:tests crates/gob-product/src/rule_cmd.rs::rule_verbs
#[test]
fn the_old_rule_words_remedy_also_names_word_show() {
    assert!(old_spelling_remedy().contains("frob rule word show WORD"));
}
