//! Scene dialect parsing and SCENE001.

// frob:ticket 01M4CXRDTCFVJ4VPZKAJ22BXS0

use crunk_scene::{
    ElementKind, SceneError, parse_scene_bytes, parse_scene_html, tag_alternative,
    unsupported_properties,
};

fn flagged(html: &str) -> Vec<String> {
    let doc = parse_scene_html(html).expect("parses");
    unsupported_properties(&doc)
        .into_iter()
        .map(|f| f.property)
        .collect()
}

// frob:tests unsupported_properties
#[test]
fn unsupported_property_is_named() {
    let doc = parse_scene_html("<div data-id=\"a\" style=\"display:flex; float:left\"></div>")
        .expect("parses");
    let found = unsupported_properties(&doc);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].property, "float");
    assert!(found[0].message.contains("float"));
    assert_eq!(found[0].line, 1);
}

// frob:tests unsupported_properties
#[test]
fn supported_properties_are_clean() {
    assert!(
        flagged("<div style=\"display:grid; gap:4px; padding:2px; aspect-ratio:1\"></div>")
            .is_empty()
    );
}

// frob:tests unsupported_properties
#[test]
fn shorthand_is_judged_by_its_name() {
    assert_eq!(
        flagged("<div style=\"background:url(a.png) center; padding:1px 2px\"></div>"),
        ["background"]
    );
}

// frob:ticket 01M8MMBFXP04QWEKR3JGBQGHRY
// frob:tests unsupported_properties
#[test]
fn a_single_colour_background_and_a_box_shadow_are_paint_and_allowed() {
    assert!(
        flagged(
            "<div style=\"background:#fff; box-shadow:0 1px 2px rgba(0,0,0,.2)\"></div><p style=\"background:var(--color-paper)\"></p>"
        )
        .is_empty()
    );
    assert_eq!(
        flagged("<div style=\"background:linear-gradient(red, blue)\"></div>"),
        ["background"]
    );
}

// frob:tests unsupported_properties
#[test]
fn the_message_names_the_alternative_or_the_allowed_set() {
    let doc = parse_scene_html(
        "<div style=\"background:url(a.png); text-shadow:none; grid-gap:4px; float:left; filter-x:1\"></div>",
    )
    .expect("parses");
    let messages: Vec<String> = unsupported_properties(&doc)
        .into_iter()
        .map(|f| f.message)
        .collect();
    assert!(messages[0].contains("background-color"), "{}", messages[0]);
    assert!(messages[1].contains("remove it"), "{}", messages[1]);
    assert!(messages[2].contains("use `gap`"), "{}", messages[2]);
    assert!(messages[3].contains("display:flex"), "{}", messages[3]);
    assert!(
        messages[4].contains("supported properties are layout"),
        "{}",
        messages[4]
    );
}

// frob:tests tag_alternative
#[test]
fn an_unknown_tag_gets_the_nearest_alternative_and_the_allowed_tags() {
    assert!(tag_alternative("select").contains("<button>"));
    assert!(tag_alternative("TABLE").contains("display:grid"));
    let other = tag_alternative("blink");
    assert!(other.starts_with("allowed tags are a,"), "{other}");
}

// frob:tests unsupported_properties
#[test]
fn vendor_prefix_is_flagged() {
    assert_eq!(
        flagged("<div style=\"-webkit-box-shadow:none\"></div>"),
        ["-webkit-box-shadow"]
    );
}

// frob:tests unsupported_properties
#[test]
fn custom_property_is_allowed() {
    assert!(flagged("<style>:root{--space-4:16px}.a{padding:var(--space-4)}</style>").is_empty());
}

// frob:tests unsupported_properties
#[test]
fn at_rule_contents_are_checked() {
    let doc =
        parse_scene_html("<style>@media (min-width:1px){.a{float:left}}</style>").expect("parses");
    assert_eq!(unsupported_properties(&doc)[0].property, "float");
    assert_eq!(doc.at_rules, ["media"]);
}

// frob:tests parse_scene_html
#[test]
fn unknown_tag_is_classified() {
    let doc = parse_scene_html("<blink data-id=\"x\"></blink><div></div>").expect("parses");
    assert_eq!(doc.elements[0].kind, ElementKind::Unknown);
    assert_eq!(doc.elements[1].kind, ElementKind::Html);
}

// frob:tests SceneDoc.duplicate_data_ids
#[test]
fn duplicate_data_ids_are_reported() {
    let doc =
        parse_scene_html("<div data-id=\"a\"></div><p data-id=\"a\"></p><p data-id=\"b\"></p>")
            .expect("parses");
    assert_eq!(doc.duplicate_data_ids(), ["a"]);
}

// frob:tests parse_scene_html
#[test]
fn nested_components_keep_case_and_parent() {
    let doc = parse_scene_html(
        "<Card data-id=\"c\">\n  <Button data-id=\"b\" variant=\"primary\"></Button>\n</Card>",
    )
    .expect("parses");
    assert_eq!(doc.components().count(), 2);
    assert_eq!(doc.elements[0].tag, "Card");
    assert_eq!(doc.elements[1].tag, "Button");
    assert_eq!(doc.elements[1].parent, Some(0));
    assert_eq!(doc.elements[1].data_id.as_deref(), Some("b"));
    assert_eq!(doc.elements[1].line, 2);
    assert_eq!(
        doc.elements[1].attributes,
        [("variant".to_owned(), "primary".to_owned())]
    );
}

// frob:tests parse_scene_html
#[test]
fn empty_input_is_an_empty_scene() {
    assert!(parse_scene_html("").expect("parses").elements.is_empty());
    assert!(
        parse_scene_html("  \n\t ")
            .expect("parses")
            .declarations
            .is_empty()
    );
}

// frob:tests parse_scene_bytes
#[test]
fn non_utf8_is_an_error() {
    assert_eq!(
        parse_scene_bytes(b"<div>\xff</div>"),
        Err(SceneError::NotUtf8 { offset: 5 })
    );
    assert!(parse_scene_bytes(b"<div></div>").is_ok());
}

// frob:tests unsupported_properties
#[test]
fn odd_whitespace_and_comments() {
    let html = "<!-- c -->\r\n<style>\r\n\t/* x */ .a {\r\n\u{a0}float : left ;\r\n}</style>";
    let doc = parse_scene_html(html).expect("parses");
    let found = unsupported_properties(&doc);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].property, "float");
    assert_eq!(found[0].line, 4);
}

// frob:tests unsupported_properties
#[test]
fn style_block_and_inline_both_checked() {
    assert_eq!(
        flagged("<style>.a{float:left}</style><div style=\"clear:both\"></div>"),
        ["float", "clear"]
    );
}

// frob:ticket 01M4CXR96GDDX460SZZVAAWD0R
// frob:tests parse_scene_html
#[test]
fn element_text_keeps_own_runs_and_skips_style_bodies() {
    let doc = parse_scene_html(
        "<style>.a { color: red }</style><div data-id=\"a\">  Hello\n   world <b>bold</b></div><p data-id=\"e\">   </p>",
    )
    .expect("parses");
    let a = doc
        .elements
        .iter()
        .find(|e| e.data_id.as_deref() == Some("a"))
        .expect("a");
    assert_eq!(a.text, ["Hello world"]);
    let b = doc.elements.iter().find(|e| e.tag == "b").expect("b");
    assert_eq!(b.text, ["bold"]);
    let e = doc
        .elements
        .iter()
        .find(|e| e.data_id.as_deref() == Some("e"))
        .expect("e");
    assert!(e.text.is_empty());
    let style = doc
        .elements
        .iter()
        .find(|e| e.tag == "style")
        .expect("style");
    assert!(style.text.is_empty());
}

// frob:ticket 01M5H30AQNZSC77EY70P28KM3V
// frob:tests data_id_problems
#[test]
fn data_id_problems_flag_missing_empty_and_repeats_once_per_extra() {
    let doc = parse_scene_html(
        "<div data-id=\"a\"></div>\n<p data-id=\"\"></p>\n<p></p>\n<p data-id=\"a\"></p>\n<p data-id=\"a\"></p>",
    )
    .expect("parses");
    let hits = crunk_scene::data_id_problems(&doc);
    assert_eq!(hits.len(), 4, "{hits:?}");
    assert_eq!(hits[0].problem, crunk_scene::DataIdProblem::Missing);
    assert!(matches!(
        hits[2].problem,
        crunk_scene::DataIdProblem::Duplicate { first_line: 1, .. }
    ));
}

// frob:ticket 01M5H30AQNZSC77EY70P28KM3V
// frob:tests unknown_tags
#[test]
fn unknown_tags_skip_components_and_svg_children() {
    let doc =
        parse_scene_html("<blink></blink><Card></Card><svg><path></path></svg>").expect("parses");
    let tags: Vec<_> = crunk_scene::unknown_tags(&doc)
        .into_iter()
        .map(|t| t.tag)
        .collect();
    assert_eq!(tags, ["blink"]);
}

// frob:ticket 01M5H30AQNZSC77EY70P28KM3V
// frob:tests unsupported_at_rules
#[test]
fn unsupported_at_rules_keep_media_and_find_nested_ones() {
    let doc = parse_scene_html(
        "<style>@import url(x);\n@media (min-width:1px){@keyframes k{from{opacity:0}}}</style>",
    )
    .expect("parses");
    let names: Vec<_> = crunk_scene::unsupported_at_rules(&doc)
        .into_iter()
        .map(|a| a.name)
        .collect();
    assert_eq!(names, ["import", "keyframes"]);
}

const SHEET: &str = "<style>\
.card { padding: 2px }\n\
#main { gap: 1px }\n\
section p { gap: 1px }\n\
div > p { gap: 1px }\n\
@media (min-width: 600px) { .card { padding: 4px } }\n\
</style>\
<section data-id=\"s\"><div data-id=\"d\" class=\"card wide\"><p data-id=\"p1\"></p></div></section>\
<p data-id=\"p2\" id=\"main\"></p>";

fn rule<'a>(
    doc: &'a crunk_scene::SceneDoc,
    selector: &str,
    nth: usize,
) -> &'a crunk_scene::SceneRule {
    doc.rules
        .iter()
        .filter(|r| r.selector == selector)
        .nth(nth)
        .expect("rule present")
}

fn tags_of(doc: &crunk_scene::SceneDoc, r: &crunk_scene::SceneRule) -> Vec<String> {
    r.matches
        .iter()
        .map(|&i| doc.elements[i].data_id.clone().unwrap_or_default())
        .collect()
}

// frob:tests parse_scene_html
#[test]
fn class_rule_matches_its_elements() {
    let doc = parse_scene_html(SHEET).expect("parses");
    let r = rule(&doc, ".card", 0);
    assert!(r.supported);
    assert_eq!(tags_of(&doc, r), ["d"]);
    assert_eq!(r.at_rule, None);
}

// frob:tests parse_scene_html
#[test]
fn id_rule_matches_its_element() {
    let doc = parse_scene_html(SHEET).expect("parses");
    assert_eq!(tags_of(&doc, rule(&doc, "#main", 0)), ["p2"]);
}

// frob:tests parse_scene_html
#[test]
fn descendant_rule_matches_only_nested_elements() {
    let doc = parse_scene_html(SHEET).expect("parses");
    assert_eq!(tags_of(&doc, rule(&doc, "section p", 0)), ["p1"]);
}

// frob:tests parse_scene_html
#[test]
fn unsupported_selector_is_flagged_and_matches_nothing() {
    let doc = parse_scene_html(SHEET).expect("parses");
    let r = rule(&doc, "div > p", 0);
    assert!(!r.supported);
    assert!(r.matches.is_empty());
}

// frob:tests parse_scene_html
#[test]
fn media_rule_is_exposed_with_its_at_rule() {
    let doc = parse_scene_html(SHEET).expect("parses");
    let r = rule(&doc, ".card", 1);
    assert_eq!(tags_of(&doc, r), ["d"]);
    let at = &doc.at_rule_sites[r.at_rule.expect("inside @media")];
    assert_eq!(at.name, "media");
    assert_eq!(at.prelude, "(min-width: 600px)");
}

// frob:ticket 01M91B1F2DWV8TJ1AFYQMKKCAJ
// frob:tests parse_scene_html
#[test]
fn a_scene_over_the_readers_size_limit_is_unparsed_not_empty() {
    let html = "<p data-id=\"x\"></p>".repeat(3 * 1024 * 1024 / 20);
    let err = parse_scene_html(&html).expect_err("over the 2 MiB parse limit");
    assert!(matches!(err, SceneError::Unparsed { .. }), "{err}");
}

// frob:ticket 01M91ABYD2ZGW4PXQA9YEABRRT
// frob:tests data_id_problems
#[test]
fn elements_nested_below_an_svg_need_no_data_id() {
    let doc =
        parse_scene_html("<svg data-id=\"s\"><g><path></path></g></svg><p></p>").expect("parses");
    let missing: Vec<_> = crunk_scene::data_id_problems(&doc)
        .into_iter()
        .map(|p| p.tag)
        .collect();
    assert_eq!(missing, ["p"]);
}

// frob:ticket 01M9GN6GDWAVJ9ERCQ9F35X3N1
// frob:tests crates/crunk-scene/src/doc.rs::parse_scene_html
#[test]
fn a_pathologically_deep_scene_ends_in_a_reading_or_an_explicit_refusal() {
    // The reader's time budget turns a scene it cannot walk in time into `Unparsed` (SCENE005),
    // never a hang; a scene it does read keeps the element cap.
    let src = format!("{}x{}", "<div>".repeat(20_000), "</div>".repeat(20_000));
    let started = std::time::Instant::now();
    match parse_scene_html(&src) {
        Ok(doc) => assert!(doc.elements.len() <= 256, "{} elements", doc.elements.len()),
        Err(SceneError::Unparsed { .. }) => {}
        Err(other) => panic!("unexpected {other}"),
    }
    assert!(
        started.elapsed() < std::time::Duration::from_secs(30),
        "took {:?}",
        started.elapsed()
    );
}

// frob:ticket 01M9GN6GDWAVJ9ERCQ9F35X3N1
// frob:tests crates/crunk-scene/src/doc.rs::parse_scene_html
#[test]
fn many_flat_elements_parse_in_linear_time() {
    let src = "<img src=\"a.png\" alt=\"x\">".repeat(16_000);
    let started = std::time::Instant::now();
    let doc = parse_scene_html(&src).expect("parses");
    assert_eq!(doc.elements.len(), 16_000);
    assert!(
        started.elapsed() < std::time::Duration::from_secs(15),
        "took {:?}",
        started.elapsed()
    );
}
