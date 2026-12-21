//! The node `config` clause (language-v2.md L19): parse, format, check.

// frob:ticket 01MAD0CKDCFCNVZ7PWS0TD864E

use grimble_model::fmt::format_file;
use grimble_model::parse::parse_file;

fn parse(src: &str) -> grimble_model::ast::ParsedFile {
    parse_file("m.grmb", src.as_bytes())
}

// frob:tests crates/grimble-model/src/parse.rs::Parser.clause_kind
#[test]
fn a_node_parses_a_config_selector() {
    let p = parse(
        "grimble = \"2\";\nmodule m;\n\nnode db : trusted { owns \"db/**\"; config \"db/*.sql\"; }\n",
    );
    assert!(p.diags.is_empty(), "{:?}", p.diags);
    assert!(format!("{:?}", p.items).contains("Config("));
}

// frob:tests crates/grimble-model/src/text.rs::clause_text
#[test]
fn config_formats_to_a_fixed_point_after_owns() {
    let src = "grimble = \"2\";\nmodule m;\n\nnode db : trusted { config \"db/*.sql\"; owns \"db/**\"; }\n";
    let once = format_file(&parse(src)).unwrap();
    assert_eq!(once, format_file(&parse(&once)).unwrap());
    assert!(once.contains("config \"db/*.sql\";"), "{once}");
    assert!(
        once.find("owns").unwrap() < once.find("config").unwrap(),
        "{once}"
    );
}

// frob:tests crates/grimble-model/src/check.rs::allowed
#[test]
fn config_is_refused_outside_a_node() {
    let src = "grimble = \"2\";\nmodule m;\n\nnode a : trusted { owns \"a/**\"; }\nnode b : trusted { owns \"b/**\"; }\nflow f : a calls b { config \"x.sql\"; }\n";
    let files = grimble_model::ModelFiles::new().with_file("m.grmb", src.as_bytes().to_vec());
    let found = grimble_model::check::check_model(&files);
    assert!(!found.is_empty(), "a flow may not carry config");
}
