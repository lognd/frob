//! A parse error points at the statement that is wrong, not at a line after it (audit 17 G6).

// frob:ticket 01M963DHJ1HRNWM1K1YCKW15RP

use grimble_model::parse::parse_file;

/// The 1-based line and the text the first diagnostic of `src` points at.
fn first_error(src: &str) -> (usize, String, String) {
    let parsed = parse_file("x.grmb", src.as_bytes());
    let d = parsed.diags.first().expect("a diagnostic").clone();
    let line = src[..d.span.start].matches('\n').count() + 1;
    (line, d.span.slice(src).to_owned(), d.message)
}

const BODY: &str = "node app : trusted {\n  owns \"src/**\"\n  may fs.read because=\"x\";\n}\n";

/// A missing `;` is reported on the statement that lacks it, and names the `;`.
// frob:tests crates/grimble-model/src/parse.rs::Parser.expect_p
#[test]
fn a_missing_semicolon_is_reported_on_its_own_line() {
    let src = format!("grimble = \"2\";\nmodule m;\n\n{BODY}");
    let (line, text, message) = first_error(&src);
    assert_eq!((line, text.as_str()), (5, "\"src/**\""), "{message}");
    assert!(message.contains("expected `;`"), "{message}");
}

/// Leading blank lines and comments shift the line, not the anchor.
// frob:tests crates/grimble-model/src/parse.rs::Parser.expect_p
#[test]
fn leading_blank_lines_and_comments_do_not_move_the_error() {
    let src = format!("grimble = \"2\";\n\n\n// a note\nmodule m;\n{BODY}");
    let (line, text, _) = first_error(&src);
    assert_eq!((line, text.as_str()), (7, "\"src/**\""));
}

/// CRLF endings keep the same anchor.
// frob:tests crates/grimble-model/src/parse.rs::Parser.expect_p
#[test]
fn crlf_endings_keep_the_anchor() {
    let src = format!("grimble = \"2\";\nmodule m;\n\n{BODY}").replace('\n', "\r\n");
    let (line, text, _) = first_error(&src);
    assert_eq!((line, text.as_str()), (5, "\"src/**\""));
}

/// Multibyte text earlier in the file does not skew the byte span.
// frob:tests crates/grimble-model/src/parse.rs::Parser.expect_p
#[test]
fn multibyte_text_before_the_error_does_not_skew_it() {
    let src = format!("grimble = \"2\";\n// caf\u{e9} \u{1f980} notes\nmodule m;\n{BODY}");
    let (line, text, _) = first_error(&src);
    assert_eq!((line, text.as_str()), (5, "\"src/**\""));
}
