//! Named grant slots `NAME="value"` (LANGUAGE.md 7.1): they parse, format as written, lower to the
//! canonical patterns, and the old colon spelling and mixed lists are refused.

// frob:ticket 01M9ZXK665XDC0PHKZ00X4CCPM

use grimble_model::fmt::format_file;
use grimble_model::parse::parse_file;
use grimble_model::{ModelFiles, check_model};

fn text(body: &str) -> String {
    format!(
        "grimble = \"2\";\nmodule m;\n\nnode a : trusted {{\n  clearance Secret;\n  owns \"src/**\";\n  {body}\n}}\n"
    )
}

/// The parse diagnostics of a node with `body`, empty when it parses.
fn parse_errors(body: &str) -> Vec<String> {
    let parsed = parse_file("design/m.grmb", text(body).as_bytes());
    parsed.diags.iter().map(|d| d.message.clone()).collect()
}

/// The MDL008 messages `check_model` yields for a node with `body`.
fn mdl008(body: &str) -> Vec<String> {
    let model = ModelFiles::new()
        .with_file("design/model.grmb", text(body).as_bytes())
        .with_root("design/model.grmb");
    check_model(&model)
        .into_iter()
        .filter(|f| f.rule.to_string() == "MDL008")
        .map(|f| f.message)
        .collect()
}

fn formatted(body: &str) -> String {
    let parsed = parse_file("design/m.grmb", text(body).as_bytes());
    assert!(!parsed.is_damaged(), "{:?}", parsed.diags);
    format_file(&parsed).expect("formats")
}

// frob:tests crates/grimble-model/src/parse.rs::grant_args
#[test]
fn named_slots_format_as_written_and_are_a_fixed_point() {
    for slots in [
        "host=\"api.example.com\"",
        "host=\"api.example.com\", port=8080",
        "host=\"127.0.0.1\", port=\"*\"",
        "host=\"*.example.com\"",
        "host=\"example.com\", host=\"*.example.com\"",
        "host=\"*\"",
    ] {
        let body = format!("may net.connect({slots}) until=2099-01-01 because=\"x\";");
        let once = formatted(&body);
        assert!(once.contains(&format!("net.connect({slots})")), "{once}");
        let again = format_file(&parse_file("design/m.grmb", once.as_bytes())).expect("formats");
        assert_eq!(once, again, "{slots}");
    }
}

// frob:tests crates/grimble-model/src/parse.rs::grant_args
#[test]
fn the_one_name_per_slot_is_accepted_on_its_atom() {
    for body in [
        "may net.listen(host=\"127.0.0.1\", port=\"*\") because=\"x\";",
        "may process.spawn(program=\"git\") because=\"x\";",
        "may env.read(name=\"HOME\") because=\"x\";",
        "may fs.read(path=\"config/**\") because=\"x\";",
    ] {
        assert!(parse_errors(body).is_empty(), "{body}");
        assert!(mdl008(body).is_empty(), "{body}: {:?}", mdl008(body));
    }
}

// frob:tests crates/grimble-model/src/parse.rs::grant_args
#[test]
fn the_colon_spelling_is_removed_not_aliased() {
    for body in [
        "may net.connect(host:\"a.example.com\") because=\"x\";",
        "may net.connect(host:\"a.example.com\", port:443) because=\"x\";",
        "may net.connect(host:*) until=2099-01-01 because=\"x\";",
        "forbid fs.write except fs.write(tmp:\"**\");",
    ] {
        assert!(!parse_errors(body).is_empty(), "{body} must not parse");
    }
}

// frob:tests crates/grimble-model/src/parse.rs::grant_args
#[test]
fn slots_are_refused_when_loose_mixed_or_unknown() {
    for body in [
        "may net.connect(\"a.example.com\", port=80) because=\"x\";",
        "may net.connect(host=\"a.example.com\", \"b.example.com\") because=\"x\";",
        "may net.connect(port=80) because=\"x\";",
        "may net.connect(host=\"*\", port=80) until=2099-01-01 because=\"x\";",
        "may net.connect(host=\"a.example.com\", port=\"80\") because=\"x\";",
        "may net.connect(host=\"a.example.com\", port=0) because=\"x\";",
        "may net.connect(host=\"a.example.com\", port=70000) because=\"x\";",
        "may net.connect(host=\"a.example.com:80\") because=\"x\";",
        "may net.connect(host=\"a.example.com\", port=\"*\", port=80) because=\"x\";",
        "may net.connect(bin=\"git\") because=\"x\";",
    ] {
        assert!(!parse_errors(body).is_empty(), "{body} must be refused");
    }
}

// frob:tests crates/grimble-model/src/parse.rs::grant_args
#[test]
fn host_confusion_in_a_grant_host_is_refused() {
    for host in [
        "example.com@evil.com",
        "user:pw@example.com",
        "https://example.com",
        "example.com/path",
        "Example.com",
        "example.com.",
        "*.com",
        "exampl\u{435}.com",
        "a..example.com",
    ] {
        let body = format!("may net.connect(host=\"{host}\") because=\"x\";");
        assert!(
            !parse_errors(&body).is_empty() || !mdl008(&body).is_empty(),
            "{host} must be refused"
        );
    }
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn a_slot_of_the_wrong_atom_kind_is_mdl008() {
    for body in [
        "may process.spawn(host=\"example.com\") because=\"x\";",
        "may env.read(program=\"git\") because=\"x\";",
        "may fs.read(host=\"example.com\") because=\"x\";",
    ] {
        let got = mdl008(body);
        assert_eq!(got.len(), 1, "{body}: {got:?}");
    }
}

// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn db_grants_take_table_and_engine_slots() {
    for body in [
        "may db.query(table=\"users\") because=\"x\";",
        "may db.exec(table=\"public.*\", engine=\"postgres\") because=\"x\";",
        "may db.ddl(engine=\"sqlite\") because=\"x\";",
        "may db.admin(table=\"a\", table=\"b\") because=\"x\";",
    ] {
        assert!(parse_errors(body).is_empty(), "{body}");
        assert!(mdl008(body).is_empty(), "{body}: {:?}", mdl008(body));
        let once = formatted(body);
        assert!(
            once.contains(
                body.split(" because")
                    .next()
                    .unwrap()
                    .trim_start_matches("may ")
            ),
            "{once}"
        );
    }
    for body in [
        "may db.query(engine=\"oracle\") because=\"x\";",
        "may db.query(table=\"us ers\") because=\"x\";",
        "may db.query(host=\"example.com\") because=\"x\";",
        "may fs.read(table=\"users\") because=\"x\";",
    ] {
        assert_eq!(mdl008(body).len(), 1, "{body}: {:?}", mdl008(body));
    }
    for body in [
        "may db.query(table=\"users\", port=80) because=\"x\";",
        "may db.query(table=\"pg:users\") because=\"x\";",
    ] {
        assert!(!parse_errors(body).is_empty(), "{body} must be refused");
    }
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn the_open_host_needs_until_and_names_the_slot_spelling() {
    let got = mdl008("may net.connect(host=\"*\") because=\"x\";");
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].contains("host=\"*\""), "{got:?}");
    assert!(!got[0].contains("host:"), "{got:?}");
}
