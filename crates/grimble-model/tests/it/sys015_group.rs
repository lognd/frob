//! Steps with no known node make one SYS015 per scenario, not one per step pair.

// frob:ticket 01M97F8ZDF279VJSFKR0WSRG42

use grimble_model::{ModelFiles, check_model};

const MODEL: &str = "grimble = \"2\";
module m;
system s;
actor dev : human;
goal dev { work; }
step dev.one;
step system.two;
step system.three;
step system.four;
scenario sc satisfies dev.work {
  dev.one -> system.two -> system.three -> system.four -> end ok;
}
";

fn sys015(text: &str) -> Vec<String> {
    check_model(
        &ModelFiles::new()
            .with_file("design/model.grmb", text.as_bytes())
            .with_rule("SYS015")
            .with_root("design/model.grmb"),
    )
    .into_iter()
    .filter(|f| f.rule.to_string() == "SYS015")
    .map(|f| f.message)
    .collect()
}

// frob:tests crates/grimble-model/src/plan_check.rs::emit_unchecked_pairs
#[test]
fn three_unchecked_pairs_of_one_scenario_are_one_finding_naming_the_steps() {
    let got = sys015(MODEL);
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].contains("3 step pair(s)"), "{got:?}");
    assert!(got[0].contains("`s.dev.one`"), "{got:?}");
}
