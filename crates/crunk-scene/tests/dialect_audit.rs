//! Re-audit fixes in the scene dialect: unterminated tags, large scenes, paint-only properties.

// frob:ticket 01M8MRHBBA28ZWPCP8D5NQ7YBA

use crunk_scene::{
    SUPPORTED_PROPERTIES, is_supported_property, parse_scene_html, unsupported_properties,
    unterminated_tag,
};
use std::fmt::Write;

// frob:tests unterminated_tag
#[test]
fn an_unterminated_tag_is_found_with_its_offset() {
    assert_eq!(unterminated_tag("<div data-id=\"a\""), Some(0));
    assert_eq!(
        unterminated_tag("<div data-id=\"a\"></div>\n<p data-id=\"b\" class=\"x"),
        Some(24)
    );
    assert_eq!(
        unterminated_tag("<div title=\"a>b\"></div><!-- <p -->"),
        None
    );
    assert_eq!(unterminated_tag("<div data-id=\"a\"></div>"), None);
}

// frob:tests parse_scene_html
#[test]
fn a_large_scene_parses_every_element() {
    let mut html = String::from("<div data-id=\"root\">");
    for i in 0..5000 {
        write!(html, "<p data-id=\"n{i}\" style=\"color:red\">t</p>").unwrap();
    }
    html.push_str("</div>");
    let doc = parse_scene_html(&html).expect("parses");
    assert_eq!(doc.elements.len(), 5001);
}

// frob:tests is_supported_property
#[test]
fn paint_and_interaction_properties_are_supported() {
    for p in [
        "cursor",
        "text-transform",
        "text-overflow",
        "white-space",
        "object-fit",
        "outline",
        "transition",
        "visibility",
        "transform",
    ] {
        assert!(is_supported_property(p), "{p}");
    }
    assert!(!is_supported_property("animation"));
    let mut sorted = SUPPORTED_PROPERTIES.to_vec();
    sorted.sort_unstable();
    assert_eq!(sorted, SUPPORTED_PROPERTIES);
}

// frob:tests unsupported_properties
#[test]
fn inline_tags_and_paint_properties_raise_no_scene001() {
    let doc = parse_scene_html(
        "<p data-id=\"p\" style=\"cursor:pointer\">a <strong data-id=\"s\">b</strong><br data-id=\"b\"></p>",
    )
    .expect("parses");
    assert!(unsupported_properties(&doc).is_empty());
    assert!(crunk_scene::unknown_tags(&doc).is_empty());
}
