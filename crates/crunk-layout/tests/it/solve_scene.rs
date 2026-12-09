//! The T1 solver driver (~BMREX1B): determinism, refusals and the edge cases of the pipeline.

// frob:ticket 01M5XCWYB9M2YSJ5EGABMREX1B

use crunk_layout::output::NodeKind;
use crunk_layout::solve::{SolveError, SolveNote, Solved, solve_scene_html};
use crunk_layout::style::TokenMap;
use crunk_layout::text::TextMeasurer;
use crunk_scene::parse_scene_html;
use std::fmt::Write;

const SCENE: &str = r#"<div data-id="root" style="width:400px;padding:8px">
<p data-id="title" style="font-size:20px">Hello world</p>
<button data-id="go" style="width:100px;height:40px">Go</button></div>"#;

fn solve_at(html: &str, tokens: &TokenMap, vp: (f32, f32)) -> Result<Solved, SolveError> {
    let doc = parse_scene_html(html).unwrap();
    solve_scene_html(&doc, tokens, vp, &mut TextMeasurer::new())
}

fn solve(html: &str) -> Result<Solved, SolveError> {
    solve_at(html, &TokenMap::new(), (800.0, 600.0))
}

#[test]
fn solve_scene_solving_twice_is_byte_identical() {
    let a = solve(SCENE).unwrap().doc.to_json().unwrap();
    let b = solve(SCENE).unwrap().doc.to_json().unwrap();
    assert_eq!(a, b);
}

#[test]
fn solve_scene_duplicate_data_id_is_refused_with_scene002() {
    let err = solve(r#"<div data-id="a"></div><div data-id="a"></div>"#).unwrap_err();
    assert!(matches!(&err, SolveError::Refused(_)) && err.to_string().contains("SCENE002"));
}

#[test]
fn solve_scene_missing_data_id_is_refused_with_scene002() {
    let err = solve(r#"<div data-id="a"><span>x</span></div>"#).unwrap_err();
    assert!(matches!(err, SolveError::Refused(_)));
}

#[test]
fn solve_scene_unknown_tag_is_an_empty_block_with_a_note() {
    let s = solve(r#"<my-widget data-id="w" style="width:50px">hi</my-widget>"#).unwrap();
    assert_eq!(s.doc.nodes[0].kind, NodeKind::Box);
    assert!(
        s.notes
            .iter()
            .any(|n| matches!(n, SolveNote::UnknownTag { id, .. } if id == "w"))
    );
}

#[test]
fn solve_scene_zero_viewport_gives_zero_size_boxes() {
    let s = solve_at(
        r#"<div data-id="r"><p data-id="t">x</p></div>"#,
        &TokenMap::new(),
        (0.0, 0.0),
    )
    .unwrap();
    assert!(s.doc.nodes.iter().any(|n| n.zero_size));
}

#[test]
fn solve_scene_root_taller_than_the_viewport_reports_page_overflow() {
    let s = solve(r#"<div data-id="r" style="height:900px"></div>"#).unwrap();
    assert!(s.notes.iter().any(
        |n| matches!(n, SolveNote::PageOverflow { amount, .. } if (*amount - 300.0).abs() < 0.01)
    ));
}

#[test]
fn solve_scene_deep_nesting_of_200_does_not_overflow_the_stack() {
    let mut html = String::new();
    for i in 0..200 {
        write!(html, r#"<div data-id="n{i}">"#).unwrap();
    }
    html.push_str(&"</div>".repeat(200));
    let s = solve(&html).unwrap();
    assert_eq!(s.doc.nodes.len(), 200);
}

#[test]
fn solve_scene_two_viewports_solve_independently() {
    let html = r#"<div data-id="r"><p data-id="t">The quick brown fox jumps over the lazy dog again and again</p></div>"#;
    let narrow = solve_at(html, &TokenMap::new(), (100.0, 600.0)).unwrap();
    let wide = solve_at(html, &TokenMap::new(), (1000.0, 600.0)).unwrap();
    let lines = |s: &Solved| {
        s.doc
            .nodes
            .iter()
            .find(|n| n.id == "t")
            .unwrap()
            .text
            .as_ref()
            .unwrap()
            .lines
    };
    assert!(lines(&narrow) > lines(&wide) && lines(&wide) == 1);
}

#[test]
fn solve_scene_nodes_keep_document_order() {
    let s = solve(SCENE).unwrap();
    let ids: Vec<_> = s.doc.nodes.iter().map(|n| n.id.as_str()).collect();
    assert_eq!(ids, ["root", "title", "go"]);
}

#[test]
fn solve_scene_unrelated_token_edit_leaves_the_solve_unchanged() {
    let a = solve_at(
        SCENE,
        &TokenMap::from_pairs([("--x", "1px")]),
        (800.0, 600.0),
    )
    .unwrap();
    let b = solve_at(
        SCENE,
        &TokenMap::from_pairs([("--x", "9px")]),
        (800.0, 600.0),
    )
    .unwrap();
    assert_eq!(a.doc, b.doc);
}

#[test]
fn solve_scene_token_bindings_are_recorded() {
    let html = r#"<div data-id="r" style="padding:var(--pad)"></div>"#;
    let s = solve_at(
        html,
        &TokenMap::from_pairs([("--pad", "4px")]),
        (800.0, 600.0),
    )
    .unwrap();
    assert_eq!(
        s.doc.nodes[0].tokens.get("padding").map(String::as_str),
        Some("pad")
    );
}

#[test]
fn solve_scene_font_outside_the_bundle_is_a_typed_error() {
    let err = solve(r#"<p data-id="t" style="font-family:'Comic Sans'">x</p>"#).unwrap_err();
    assert!(matches!(err, SolveError::Text(_)));
}

// frob:tests crates/crunk-layout/src/solve/mod.rs::solve_scene_html
#[test]
fn solve_scene_unsupported_selector_is_refused() {
    let err = solve(r#"<style>.a > .b { padding: 32px }</style><div data-id="r" class="a"></div>"#)
        .unwrap_err();
    assert!(matches!(err, SolveError::StylesheetNotApplied(_)));
    assert!(err.to_string().contains("STYLESHEET"));
}

// frob:tests crates/crunk-layout/src/solve/mod.rs::solve_scene_html
#[test]
fn solve_scene_supported_rule_applies_to_matching_element() {
    let s = solve(
        r#"<style>.a { width: 40px; height: 10px }</style><div data-id="r" class="a"></div>"#,
    )
    .unwrap();
    let n = &s.doc.nodes[0];
    assert!((n.width - 40.0).abs() < 0.01 && (n.height - 10.0).abs() < 0.01);
}

// frob:tests crates/crunk-layout/src/solve/mod.rs::solve_scene_html
#[test]
fn solve_scene_inline_style_overrides_rule() {
    let s = solve(
        r#"<style>.a { width: 40px; height: 10px }</style><div data-id="r" class="a" style="width:7px"></div>"#,
    )
    .unwrap();
    assert!((s.doc.nodes[0].width - 7.0).abs() < 0.01);
}

// frob:tests crates/crunk-layout/src/solve/mod.rs::solve_scene_html
#[test]
fn solve_scene_rule_does_not_touch_other_elements() {
    let s = solve(
        r#"<style>.a { width: 40px }</style><div data-id="r"><p data-id="o" style="height:5px"></p></div>"#,
    )
    .unwrap();
    assert!(s.doc.nodes.iter().all(|n| (n.width - 40.0).abs() > 0.01));
}

// frob:tests crates/crunk-layout/src/solve/mod.rs::solve_scene_html
#[test]
fn solve_scene_media_block_is_refused() {
    let err = solve(
        r#"<style>@media (min-width: 500px) { .g { width: 10px } }</style><div data-id="r"></div>"#,
    )
    .unwrap_err();
    assert!(matches!(err, SolveError::StylesheetNotApplied(_)));
}

// frob:tests crates/crunk-layout/src/solve/mod.rs::solve_scene_html
#[test]
fn solve_scene_empty_style_and_inline_styles_still_solve() {
    let s = solve(r#"<style></style><div data-id="r" style="padding:8px"></div>"#).unwrap();
    assert_eq!(s.doc.nodes.len(), 1);
}

// frob:ticket 01M8MM9TAQQCX1EM7S704TF8NH
/// The pilot checkout's card row (Expiry and Security code), trimmed from `checkout.mobile`: two
/// `width:100%; flex-grow:1` columns in a 12px-gap row inside a padded 390px card. Chrome gives each
/// input an intrinsic width, so the columns cannot shrink below it and the row spills out of the card.
const CARD_ROW: &str = r#"<div data-id="card" style="width:390px;padding:16px;display:flex;flex-direction:column">
<div data-id="row" style="display:flex;flex-direction:row;gap:12px">
<div data-id="exp" style="display:flex;flex-direction:column;width:100%;flex-grow:1"><label data-id="exp-l" style="font-size:14px">Expiry</label><input data-id="exp-in" style="height:48px;padding-left:12px;padding-right:12px;border-width:1px;border-style:solid;font-size:16px;box-sizing:border-box"></input></div>
<div data-id="cvc" style="display:flex;flex-direction:column;width:100%;flex-grow:1"><label data-id="cvc-l" style="font-size:14px">Security code</label><input data-id="cvc-in" style="height:48px;padding-left:12px;padding-right:12px;border-width:1px;border-style:solid;font-size:16px;box-sizing:border-box"></input></div>
</div></div>"#;

fn node<'a>(s: &'a Solved, id: &str) -> &'a crunk_layout::output::SolvedNode {
    s.doc.nodes.iter().find(|n| n.id == id).unwrap()
}

// frob:tests crates/crunk-layout/src/solve/prepare.rs::control_size
#[test]
fn solve_scene_a_text_input_with_auto_width_has_the_browser_intrinsic_width() {
    let s = solve(
        r#"<div data-id="r" style="display:flex;flex-direction:row"><input data-id="i" style="font-size:16px;box-sizing:border-box;padding-left:12px;padding-right:12px"></input></div>"#,
    )
    .unwrap();
    let i = node(&s, "i");
    assert_eq!(i.kind, NodeKind::Box);
    assert!((i.width - (16.0 * 11.5 + 24.0)).abs() < 0.01, "{}", i.width);
    assert!((i.height - 19.2).abs() < 0.01, "{}", i.height);
}

// frob:tests crates/crunk-layout/src/solve/prepare.rs::control_size
#[test]
fn solve_scene_an_explicit_input_size_beats_the_intrinsic_one() {
    let s = solve(
        r#"<div data-id="r"><input data-id="i" style="width:50px;height:30px"></input></div>"#,
    )
    .unwrap();
    let i = node(&s, "i");
    assert!((i.width - 50.0).abs() < 0.01 && (i.height - 30.0).abs() < 0.01);
}

// frob:tests crates/crunk-layout/src/solve/prepare.rs::control_size
#[test]
fn solve_scene_checkbox_radio_and_hidden_controls_have_their_own_sizes() {
    let s = solve(
        r#"<div data-id="r" style="display:flex;flex-direction:row;align-items:flex-start"><input data-id="c" type="checkbox"></input><input data-id="o" type="radio"></input><input data-id="h" type="hidden"></input></div>"#,
    )
    .unwrap();
    for id in ["c", "o"] {
        let n = node(&s, id);
        assert!((n.width - 13.0).abs() < 0.01 && (n.height - 13.0).abs() < 0.01);
    }
    assert!(node(&s, "h").width.abs() < 0.01);
}

// frob:tests crates/crunk-layout/src/solve/prepare.rs::control_size
#[test]
fn solve_scene_the_pilot_checkout_card_row_overflows_its_card_like_chrome() {
    let s = solve_at(CARD_ROW, &TokenMap::new(), (390.0, 800.0)).unwrap();
    let (card, cvc) = (node(&s, "card"), node(&s, "cvc"));
    let card_right = card.x + card.width - 16.0;
    // Each column is at least its input's intrinsic border-box (184 + 24 + 2), so the row is
    // wider than the 358px content box and the second column ends past the card's padding box.
    assert!(
        cvc.x + cvc.width > card_right + 0.5,
        "cvc right edge {}",
        cvc.x + cvc.width
    );
}

// frob:ticket 01M8MMBFJMJ1GHJ4S4H82MHB0Z
#[test]
fn solve_scene_defaults_to_border_box_so_full_width_with_padding_fits() {
    let s = solve(
        r#"<div data-id="p" style="width:300px"><div data-id="c" style="width:100%;padding:20px"></div><div data-id="x" style="width:100%;padding:20px;box-sizing:content-box"></div></div>"#,
    )
    .unwrap();
    let w = |id: &str| s.doc.nodes.iter().find(|n| n.id == id).unwrap().width;
    assert!((w("c") - 300.0).abs() < 0.01);
    assert!((w("x") - 340.0).abs() < 0.01);
}

// frob:tests crates/crunk-layout/src/solve/mod.rs::solve_scene_html
#[test]
fn solve_scene_refuses_a_nan_infinite_negative_or_huge_viewport() {
    for vp in [
        (f32::NAN, 600.0),
        (800.0, f32::INFINITY),
        (-1.0, 600.0),
        (800.0, f32::NEG_INFINITY),
        (1.0e9, 600.0),
    ] {
        let err = solve_at(SCENE, &TokenMap::new(), vp).unwrap_err();
        assert!(matches!(err, SolveError::BadViewport { .. }), "{vp:?}");
    }
}

// frob:tests crates/crunk-layout/src/solve/mod.rs::solve_scene_html
#[test]
fn solve_scene_refuses_an_absurd_font_size_instead_of_overflowing() {
    for style in [
        "font-size:1e30px",
        "font-size:20000px",
        "line-height:100000",
        "letter-spacing:1e20px",
    ] {
        let html = format!(r#"<p data-id="t" style="{style}">x</p>"#);
        let err = solve(&html).unwrap_err();
        assert!(matches!(err, SolveError::Style(_)), "{style}: {err}");
    }
}

// frob:tests crates/crunk-layout/src/solve/mod.rs::solve_scene_html
#[test]
fn solve_scene_a_zero_width_parent_still_solves_with_finite_children() {
    let s = solve(
        r#"<div data-id="p" style="display:flex;width:0px;height:0px"><p data-id="c" style="flex:1 1 0px">word</p></div>"#,
    )
    .unwrap();
    assert!(
        s.doc
            .nodes
            .iter()
            .all(|n| n.width.is_finite() && n.height.is_finite())
    );
    assert!(s.doc.nodes.iter().any(|n| n.id == "p" && n.zero_size));
}

// frob:ticket 01M9BV36GMBWQJSC2TJS3YT0AZ
// frob:tests crates/crunk-layout/src/solve/error.rs::SolveError
#[test]
fn solve_scene_refusal_counts_the_elements_instead_of_listing_each() {
    let err = solve("<div><span>x</span><span>y</span><span>z</span></div>").unwrap_err();
    let text = err.to_string();
    assert!(
        text.contains("4 element(s) lack a unique data-id"),
        "{text}"
    );
    assert_eq!(
        text.matches("element `").count(),
        1,
        "only the first is named: {text}"
    );
}
