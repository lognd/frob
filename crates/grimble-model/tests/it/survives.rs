//! `survives` and `survives all but` claims (language-v2.md 9, slice L12): parsed, folded, printed and
//! checked; an empty `all but` list and a unit that cannot go out are refused.

// frob:ticket 01MA5Q7EBJYZKEX23T5HQDM8HT

use grimble_model::fmt::format_file;
use grimble_model::parse::parse_file;

const H: &str = "grimble = \"2\";\nmodule m;\n";

fn printed(body: &str) -> String {
    let src = format!("{H}{body}");
    let f = parse_file("m.grmb", src.as_bytes());
    assert!(f.diags.is_empty(), "{:?}\n{src}", f.diags);
    format_file(&f).expect("formats")
}

#[test]
// frob:tests crates/grimble-model/src/parse/unbuilt.rs::relation_clause
fn survives_forms_round_trip() {
    for body in [
        "claim k { g survives db, cache; }\n",
        "claim k { g survives all but api; }\n",
        "claim k { s.u.buy survives all but api; }\n",
    ] {
        let once = printed(body);
        assert_eq!(printed(&once.replacen(H, "", 1)), once, "{body}");
        assert!(once.contains("survives"), "{once}");
    }
    assert!(printed("claim k { g survives all but a, b; }\n").contains("survives all but a, b"));
}

#[test]
// frob:tests crates/grimble-model/src/parse/unbuilt.rs::relation_clause
fn empty_all_but_list_is_refused() {
    let src = format!("{H}claim k {{ g survives all but; }}\n");
    let f = parse_file("m.grmb", src.as_bytes());
    assert!(
        f.diags.iter().any(|d| d.message.contains("needs a list")),
        "{:?}",
        f.diags
    );
}
