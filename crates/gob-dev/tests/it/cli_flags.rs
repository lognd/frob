//! The generated CLI reference lists the flags, not only the verbs.
// frob:ticket 01M9BEDR1XAM9A0R53M03EKZKX

use gob_cli::{FlagDoc, FlagDocs};
use gob_dev::render::cli::render_product;

/// A switch with an alias and a valued flag, as a verb declares them.
fn docs() -> FlagDocs {
    let flag = |long: &str, short: Option<char>, value: Option<&str>, help: &str| FlagDoc {
        long: long.to_owned(),
        short,
        value: value.map(str::to_owned),
        help: help.to_owned(),
    };
    FlagDocs {
        globals: vec![flag("quiet", Some('q'), None, "Be quiet")],
        verbs: [(
            "ticket new".to_owned(),
            vec![flag("title", None, Some("TEXT"), "The a|b title")],
        )]
        .into(),
    }
}

/// The page has a global-flag row and a per-verb row, with the value placeholder and an escaped cell.
// frob:tests crates/gob-dev/src/render/cli.rs::render_product
#[test]
fn the_page_lists_global_and_verb_flags() {
    let page = render_product("frob", &[], Some(&docs()));
    assert!(page.contains("| `-q, --quiet` | Be quiet |"), "{page}");
    assert!(
        page.contains("| `ticket new` | `--title <TEXT>` | The a\\|b title |"),
        "{page}"
    );
}

/// A product with no known command root gets the verb table only.
// frob:tests crates/gob-dev/src/render/cli.rs::render_product
#[test]
fn a_product_without_a_command_root_has_no_flag_section() {
    let page = render_product("any", &[], None);
    assert!(!page.contains("## Flags"), "{page}");
}
