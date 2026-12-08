//! `crunk:waive` reading, binding and the exceptions it grants.

// frob:ticket 01M43ATASM383KB9130JY79XVV

use crunk_rules::waiver::{exceptions, scan};
use gob_languages::Language;
use gob_rules::ExceptionKind;

// frob:tests crates/crunk-rules/src/waiver.rs::scan
#[test]
fn a_trailing_waiver_covers_its_own_line() {
    let text = ".a {\n  padding: 13px; /* crunk:waive SPACE001 reason=\"legacy embed\" */\n}\n";
    let w = scan(Some(Language::Css), text);
    assert_eq!(w.len(), 1);
    assert_eq!((w[0].rule.as_str(), w[0].line), ("SPACE001", 2));
    assert_eq!(w[0].reason.as_deref(), Some("legacy embed"));
    let r = w[0].covers.clone().expect("region");
    assert!(text[r].contains("padding: 13px;"));
}

// frob:tests crates/crunk-rules/src/waiver.rs::scan
#[test]
fn a_leading_waiver_covers_the_next_declaration_up_to_its_semicolon() {
    let text = ".a {\n  /* crunk:waive SPACE001 reason=\"why\" */\n\n  padding: 13px;\n  margin: 7px;\n}\n";
    let r = scan(Some(Language::Css), text)[0]
        .covers
        .clone()
        .expect("region");
    assert_eq!(text[r].trim(), "padding: 13px;");
}

// frob:tests crates/crunk-rules/src/waiver.rs::scan
#[test]
fn a_waiver_with_nothing_after_it_is_an_orphan() {
    let text = ".a { padding: 1px; }\n/* crunk:waive SPACE001 reason=\"why\" */\n";
    assert_eq!(scan(Some(Language::Css), text)[0].covers, None);
}

// frob:tests crates/crunk-rules/src/waiver.rs::scan
#[test]
fn reasons_missing_blank_or_quoted_with_escapes_are_read() {
    let read = |language, text: &str| -> Vec<(String, Option<String>)> {
        scan(Some(language), text)
            .into_iter()
            .map(|w| (w.rule, w.reason))
            .collect()
    };
    let css = "/* crunk:waive A001 */\n/* crunk:waive C003 reason=\"say \\\"hi\\\"\" */\n";
    assert_eq!(
        read(Language::Css, css),
        [
            ("A001".to_owned(), None),
            ("C003".to_owned(), Some("say \"hi\"".to_owned()))
        ]
    );
    let js = "// crunk:waive B002 reason=\"\"\nconst a = 1;\n";
    assert_eq!(read(Language::JavaScript, js), [("B002".to_owned(), None)]);
    let html = "<!-- crunk:waive D004 reason=\"x\" -->\n<p></p>\n";
    assert_eq!(
        read(Language::Html, html),
        [("D004".to_owned(), Some("x".to_owned()))]
    );
}

// frob:ticket 01M9A2G2928CA07KDHS8X87690
// frob:tests crates/crunk-rules/src/waiver.rs::scan
#[test]
fn waiver_text_in_a_string_or_attribute_is_not_a_waiver() {
    let forged = [
        (
            "a.js",
            "const a = \"// crunk:waive COLOR001 reason=\\\"forged\\\"\";
",
        ),
        (
            "a.js",
            "const a = `
/* crunk:waive COLOR001 reason=\"forged\" */
`;
",
        ),
        (
            "a.html",
            "<p title=\"<!-- crunk:waive COLOR001 reason=&quot;f&quot; -->\">x</p>
",
        ),
        (
            "a.css",
            ".a { content: \"/* crunk:waive COLOR001 reason='forged' */\"; }
",
        ),
    ];
    for (path, text) in forged {
        assert!(scan(Language::detect(path), text).is_empty(), "{text}");
        assert!(
            exceptions(path, text).is_empty(),
            "a forged waiver grants nothing: {text}"
        );
    }
    assert!(scan(None, "/* crunk:waive A001 */").is_empty());
}

// frob:ticket 01M9A2G2928CA07KDHS8X87690
// frob:tests crates/crunk-rules/src/waiver.rs::scan
#[test]
fn a_comment_inside_an_html_style_or_script_is_a_waiver() {
    let html = "<style>\n.a {\n  /* crunk:waive SPACE001 reason=\"why\" */\n  padding: 13px;\n}\n</style>\n<script>\n// crunk:waive COLOR001 reason=\"y\"\nlet c = 1;\n</script>\n";
    let got: Vec<_> = scan(Some(Language::Html), html)
        .into_iter()
        .map(|w| w.rule)
        .collect();
    assert_eq!(got, ["SPACE001", "COLOR001"]);
}

// frob:tests crates/crunk-rules/src/waiver.rs::scan
#[test]
fn prose_and_malformed_comments_are_not_waivers() {
    for text in [
        "/* about crunk:waive here */",
        "/* crunk:waive */",
        "/* crunk:waiver X001 */",
        "const s = \"crunk:waive X001 reason=\\\"y\\\"\";",
        "/* crunk:waive X001 reason=\"never closes */",
    ] {
        assert!(scan(Some(Language::Css), text).is_empty(), "{text}");
    }
}

// frob:tests crates/crunk-rules/src/waiver.rs::exceptions
#[test]
fn only_a_reasoned_waiver_of_a_waivable_rule_grants_an_exception() {
    let text = concat!(
        ".a {\n",
        "  color: red; /* crunk:waive COLOR001 reason=\"brand red\" */\n",
        "  color: blue; /* crunk:waive COLOR001 */\n",
        "  gap: 3px; /* crunk:waive ORG002 reason=\"nope\" */\n",
        "  gap: 5px; /* crunk:waive WAIVE001 reason=\"nope\" */\n",
        "}\n",
    );
    let ex = exceptions("a.css", text);
    assert_eq!(ex.len(), 1);
    assert_eq!(ex[0].exception.rule.as_str(), "COLOR001");
    assert_eq!(ex[0].exception.kind, ExceptionKind::Accept);
    assert_eq!(ex[0].exception.reason, "brand red");
    assert_eq!(ex[0].path, "a.css");
}
