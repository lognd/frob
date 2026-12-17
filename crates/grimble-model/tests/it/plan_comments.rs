//! Plan-section comments survive `fmt` exactly once, and arm directives bind under the scenario's own anchor.

// frob:ticket 01M905SVJ96TAEN0BNAZGS2CQS

use grimble_model::fmt::format_file;
use grimble_model::fold::fold_file;
use grimble_model::parse::parse_file;

const H: &str = "grimble = \"2\";\nmodule m;\n";

const ARMS: &str = "system s {\n  actor customer : human;\n  goal customer { attr dimension = action; buy; }\n  step customer.pays : { ok, declined };\n  step system.confirm;\n  scenario chain_flow satisfies customer.buy {\n    customer.pays => {\n      // frob:doc docs/x.md#arm\n      ok => system.confirm -> end ok;\n      declined => end ok;\n    }\n  }\n}\n";

fn printed(body: &str) -> String {
    let src = format!("{H}{body}");
    let f = parse_file("m.grmb", src.as_bytes());
    assert!(f.diags.is_empty(), "{:?}\n{src}", f.diags);
    format_file(&f).expect("formats")
}

// frob:tests crates/grimble-model/src/fmt.rs::format_file
#[test]
fn a_comment_before_a_braced_ambient_prints_once() {
    let out = printed(
        "system s {\n  // keep-me-ambient\n  on_fault terminate { verified_by \"tests/a.py\"; }\n}\n",
    );
    assert_eq!(out.matches("keep-me-ambient").count(), 1, "{out}");
}

// frob:ticket 01M9X0E2DP55FA18JGF532GEXA
// frob:tests crates/grimble-model/src/keywords.rs::renamed_message
#[test]
fn the_old_spellings_of_renamed_words_name_the_new_one() {
    for (src, old, new) in [
        ("system s { ambient terminate; }", "ambient", "on_fault"),
        ("system s { on_fault escalate; }", "escalate", "propagate"),
        (
            "template t { excuse net.listen for lang(rust) because=\"x\"; }",
            "excuse",
            "exempt",
        ),
    ] {
        let f = parse_file("m.grmb", format!("{H}{src}\n").as_bytes());
        let want = format!("`{old}` was renamed to `{new}`");
        let hit = f
            .diags
            .iter()
            .any(|d| d.rule == "MDL000" && d.message.contains(&want));
        assert!(hit, "{old}: {:?}", f.diags);
    }
}

// frob:tests crates/grimble-model/src/fmt.rs::format_file
#[test]
fn a_comment_before_an_arm_is_kept_once() {
    let out = printed(ARMS);
    assert_eq!(out.matches("frob:doc docs/x.md#arm").count(), 1, "{out}");
}

// frob:tests crates/grimble-model/src/fmt.rs::format_file
#[test]
fn formatting_a_commented_arm_is_idempotent() {
    let once = printed(ARMS);
    let again = printed(once.strip_prefix(H).expect("header"));
    assert_eq!(once, again);
}

// frob:tests crates/grimble-model/src/fold.rs::fold_file
#[test]
fn an_arm_directive_binds_under_a_scenario_in_a_system_named_chain() {
    let src = format!("{H}{}", ARMS.replacen("system s", "system chain", 1));
    let f = parse_file("m.grmb", src.as_bytes());
    let folded = fold_file(&f, "").expect("folds");
    let anchors: Vec<&str> = folded
        .directives
        .iter()
        .map(|d| d.anchor.as_str())
        .collect();
    assert_eq!(anchors, ["scenario/chain.chain_flow/arm[customer.pays.ok]"]);
}
