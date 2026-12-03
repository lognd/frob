//! LAYOUT001/002 findings ignore out-of-flow overlays and clipped containers, and stay fast on a
//! wide flat list.

// frob:ticket 01M8MRGYTJ0JHBV77Q08FDAC8Q

use crunk_layout::findings::{child_overflows, sibling_overlaps};
use crunk_layout::solve::solve_scene_html;
use crunk_layout::style::TokenMap;
use crunk_layout::text::TextMeasurer;
use crunk_scene::parse_scene_html;
use std::fmt::Write;

fn solve(html: &str) -> crunk_layout::output::LayoutSolve {
    let doc = parse_scene_html(html).unwrap();
    solve_scene_html(
        &doc,
        &TokenMap::new(),
        (800.0, 600.0),
        &mut TextMeasurer::new(),
    )
    .unwrap()
    .doc
}

// frob:tests child_overflows
#[test]
fn findings_report_in_flow_overflow() {
    let doc = solve(
        r#"<div data-id="r" style="width:200px;height:100px">
<div data-id="c" style="width:300px;height:20px"></div></div>"#,
    );
    assert!(child_overflows(&doc).iter().any(|o| o.node.id == "c"));
}

// frob:tests sibling_overlaps
#[test]
fn findings_skip_absolute_and_fixed_overlays() {
    let doc = solve(
        r#"<div data-id="r" style="width:200px;height:100px;position:relative">
<div data-id="a" style="width:200px;height:100px"></div>
<div data-id="badge" style="position:absolute;top:0;left:0;width:300px;height:30px"></div>
<div data-id="fx" style="position:fixed;top:0;left:0;width:50px;height:30px"></div></div>"#,
    );
    assert!(sibling_overlaps(&doc).is_empty());
    assert!(child_overflows(&doc).is_empty());
}

// frob:tests child_overflows
#[test]
fn findings_skip_spill_from_a_clipping_parent() {
    let clipped = solve(
        r#"<div data-id="r" style="width:100px;height:100px;overflow:hidden">
<div data-id="wide" style="width:300px;height:20px"></div></div>"#,
    );
    assert!(child_overflows(&clipped).is_empty());
    let open = solve(
        r#"<div data-id="r" style="width:100px;height:100px">
<div data-id="wide" style="width:300px;height:20px"></div></div>"#,
    );
    assert_eq!(child_overflows(&open).len(), 1);
}

// frob:tests sibling_overlaps
#[test]
fn findings_sweep_handles_a_large_flat_list() {
    let mut html = String::from(r#"<div data-id="r" style="display:flex;width:60000px">"#);
    for i in 0..3000 {
        write!(
            html,
            r#"<div data-id="n{i}" style="width:20px;height:20px;flex:none"></div>"#
        )
        .unwrap();
    }
    html.push_str("</div>");
    let doc = solve(&html);
    assert!(sibling_overlaps(&doc).is_empty());
}

// frob:ticket 01M8MRHCYFGMK0RF3AEJT6RCJR
// frob:tests solve_scene_html
// frob:tests crates/crunk-layout/src/style/tokens.rs::TokenMap.substitute
#[test]
fn a_wide_token_alias_diamond_resolves_without_blowing_up() {
    let mut tokens = TokenMap::new();
    tokens.insert("--w0", "4px");
    for i in 1..=16 {
        let p = i - 1;
        tokens.insert(format!("--w{i}"), format!("var(--w{p}) var(--w{p})"));
    }
    let doc = parse_scene_html(r#"<div data-id="r" style="margin:var(--w16)"></div>"#).unwrap();
    // The expansion is 65536 lengths, which is not a valid margin: it must end promptly with a
    // refusal rather than a layout.
    let solved = solve_scene_html(&doc, &tokens, (800.0, 600.0), &mut TextMeasurer::new());
    assert!(solved.is_err(), "an oversized margin is refused");
    let resolved = tokens
        .substitute("var(--w16)")
        .expect("the diamond resolves");
    assert_eq!(resolved.split_whitespace().count(), 65536);
}

// frob:tests solve_scene_html
#[test]
fn a_token_chain_past_the_depth_cap_is_a_clear_error() {
    let mut tokens = TokenMap::new();
    tokens.insert("--t0", "10px");
    for i in 1..=40 {
        tokens.insert(format!("--t{i}"), format!("var(--t{})", i - 1));
    }
    let doc = parse_scene_html(r#"<div data-id="r" style="width:var(--t40)"></div>"#).unwrap();
    let err = solve_scene_html(&doc, &tokens, (800.0, 600.0), &mut TextMeasurer::new())
        .expect_err("too deep");
    assert!(err.to_string().contains("32 levels"), "{err}");
}

// frob:tests sibling_overlaps
#[test]
fn findings_stop_at_the_overlap_cap_for_a_fully_stacked_list() {
    let mut html = String::from(r#"<div data-id="r" style="display:flex;width:400px">"#);
    for i in 0..500 {
        write!(
            html,
            r#"<div data-id="n{i}" style="width:20px;height:20px;flex:none;margin-right:-20px"></div>"#
        )
        .unwrap();
    }
    html.push_str("</div>");
    let doc = solve(&html);
    assert_eq!(
        sibling_overlaps(&doc).len(),
        crunk_layout::findings::MAX_OVERLAPS
    );
}
