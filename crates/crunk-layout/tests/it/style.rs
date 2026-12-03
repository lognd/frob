//! Style mapping: per-property taffy styles, tokens, and the acceptance edge cases.

// frob:ticket 01M5XCWXYNXW0RW8VRDQPY31M6

use crunk_layout::style::{
    ElementRef, FindingKind, MappedStyle, ParentCtx, StyleError, TokenMap, map_declarations,
};
use taffy::style_helpers::{TaffyGridLine, TaffyGridSpan};
use taffy::{
    AlignContent, AlignItems, BoxSizing, Dimension, Display, FlexDirection, FlexWrap, GridAutoFlow,
    GridPlacement, LengthPercentage, LengthPercentageAuto, Position, Size,
};

const EL: ElementRef<'static> = ElementRef {
    data_id: "box",
    line: 7,
};

fn decls(css: &str) -> Vec<(String, String)> {
    css.split(';')
        .filter_map(|d| d.split_once(':'))
        .map(|(k, v)| (k.trim().to_owned(), v.trim().to_owned()))
        .collect()
}

fn try_map(css: &str, tokens: &TokenMap, parent: ParentCtx) -> Result<MappedStyle, StyleError> {
    map_declarations(EL, &decls(css), tokens, parent)
}

fn map(css: &str) -> MappedStyle {
    try_map(css, &TokenMap::new(), ParentCtx::DEFINITE).expect("maps")
}

fn kinds(m: &MappedStyle) -> Vec<FindingKind> {
    m.findings.iter().map(|f| f.kind).collect()
}

const INDEFINITE: ParentCtx = ParentCtx {
    width_definite: false,
    height_definite: false,
};

// frob:tests map_declarations
#[test]
fn prop_display_and_defaults() {
    let m = map("");
    assert_eq!(m.style.display, Display::Block);
    assert_eq!(m.style.box_sizing, BoxSizing::BorderBox);
    assert_eq!(map("display:flex").style.display, Display::Flex);
    assert_eq!(map("display:grid").style.display, Display::Grid);
    assert_eq!(
        map("box-sizing:content-box").style.box_sizing,
        BoxSizing::ContentBox
    );
}

// frob:tests map_declarations
#[test]
fn prop_position_and_insets() {
    let m = map("position:absolute;top:4px;left:10%;right:1rem");
    assert_eq!(m.style.position, Position::Absolute);
    assert_eq!(m.style.inset.top, LengthPercentageAuto::length(4.0));
    assert_eq!(m.style.inset.left, LengthPercentageAuto::percent(0.1));
    assert_eq!(m.style.inset.right, LengthPercentageAuto::length(16.0));
    assert_eq!(m.style.inset.bottom, LengthPercentageAuto::auto());
}

// frob:tests map_declarations
#[test]
fn prop_position_and_insets_part_2() {
    let m = map("inset:1px 2px");
    assert_eq!(m.style.inset.top, LengthPercentageAuto::length(1.0));
    assert_eq!(m.style.inset.left, LengthPercentageAuto::length(2.0));
}

// frob:tests map_declarations
#[test]
fn prop_sizes_min_max() {
    let m =
        map("width:100px;height:50%;min-width:10px;max-width:200px;min-height:0;max-height:none");
    assert_eq!(
        m.style.size,
        Size {
            width: Dimension::length(100.0),
            height: Dimension::percent(0.5)
        }
    );
    assert_eq!(m.style.min_size.width, LengthPercentageAuto::length(10.0));
    assert_eq!(m.style.max_size.width, LengthPercentageAuto::length(200.0));
    assert_eq!(m.style.min_size.height, LengthPercentageAuto::length(0.0));
    assert_eq!(m.style.max_size.height, LengthPercentageAuto::auto());
}

// frob:tests map_declarations
#[test]
fn prop_margin_padding_border() {
    let m = map("margin:1px 2px 3px 4px;padding:5px 6px;border:2px solid red");
    assert_eq!(m.style.margin.top, LengthPercentageAuto::length(1.0));
    assert_eq!(m.style.margin.left, LengthPercentageAuto::length(4.0));
    assert_eq!(m.style.padding.top, LengthPercentage::length(5.0));
    assert_eq!(m.style.padding.right, LengthPercentage::length(6.0));
    assert_eq!(m.style.border.bottom, LengthPercentage::length(2.0));
    assert_eq!(
        map("margin:auto").style.margin.left,
        LengthPercentageAuto::auto()
    );
    assert_eq!(
        map("padding-left:7px").style.padding.left,
        LengthPercentage::length(7.0)
    );
}

// frob:tests map_declarations
#[test]
fn prop_gap_forms() {
    let m = map("gap:4px 8px");
    assert_eq!(m.style.gap.height, LengthPercentage::length(4.0));
    assert_eq!(m.style.gap.width, LengthPercentage::length(8.0));
}

// frob:tests map_declarations
#[test]
fn prop_gap_forms_part_2() {
    let m = map("gap:6px;column-gap:2px");
    assert_eq!(m.style.gap.height, LengthPercentage::length(6.0));
    assert_eq!(m.style.gap.width, LengthPercentage::length(2.0));
}

// frob:tests map_declarations
#[test]
fn prop_flex_both_wrap_directions() {
    let m = map("display:flex;flex-direction:row;flex-wrap:wrap");
    assert_eq!(m.style.flex_direction, FlexDirection::Row);
    assert_eq!(m.style.flex_wrap, FlexWrap::Wrap);
}

// frob:tests map_declarations
#[test]
fn prop_flex_both_wrap_directions_part_2() {
    let m = map("display:flex;flex-direction:column-reverse;flex-wrap:wrap-reverse");
    assert_eq!(m.style.flex_direction, FlexDirection::ColumnReverse);
    assert_eq!(m.style.flex_wrap, FlexWrap::WrapReverse);
}

// frob:tests map_declarations
#[test]
fn prop_flex_both_wrap_directions_part_3() {
    let m = map("flex-flow:column wrap");
    assert_eq!(m.style.flex_direction, FlexDirection::Column);
    assert_eq!(m.style.flex_wrap, FlexWrap::Wrap);
}

// frob:tests map_declarations
#[test]
fn prop_flex_shorthand() {
    let m = map("flex:1");
    assert_eq!((m.style.flex_grow, m.style.flex_shrink), (1.0, 1.0));
    assert_eq!(m.style.flex_basis, Dimension::percent(0.0));
}

// frob:tests map_declarations
#[test]
fn prop_flex_shorthand_part_2() {
    let m = map("flex:2 0 10px");
    assert_eq!((m.style.flex_grow, m.style.flex_shrink), (2.0, 0.0));
    assert_eq!(m.style.flex_basis, Dimension::length(10.0));
}

// frob:tests map_declarations
#[test]
fn prop_flex_shorthand_part_3() {
    let m = map("flex:none");
    assert_eq!((m.style.flex_grow, m.style.flex_shrink), (0.0, 0.0));
    assert_eq!(m.style.flex_basis, Dimension::auto());
    assert_eq!(
        map("flex-basis:25%").style.flex_basis,
        Dimension::percent(0.25)
    );
}

// frob:tests map_declarations
#[test]
fn prop_alignment() {
    let m = map(
        "align-items:center;justify-content:space-between;align-content:flex-end;align-self:stretch",
    );
    assert_eq!(m.style.align_items, AlignItems::CENTER);
    assert_eq!(m.style.justify_content, AlignContent::SPACE_BETWEEN);
    assert_eq!(m.style.align_content, AlignContent::FLEX_END);
    assert_eq!(m.style.align_self, Some(AlignItems::STRETCH));
}

// frob:tests map_declarations
#[test]
fn prop_aspect_ratio() {
    assert_eq!(
        map("aspect-ratio:16 / 9").style.aspect_ratio,
        Some(16.0 / 9.0)
    );
    assert_eq!(map("aspect-ratio:2").style.aspect_ratio, Some(2.0));
    assert_eq!(map("aspect-ratio:auto").style.aspect_ratio, None);
}

// frob:tests map_declarations
#[test]
fn prop_grid_tracks_and_flow() {
    use taffy::{GridTemplateComponent, MaxTrackSizingFunction, MinTrackSizingFunction};
    let m = map(
        "display:grid;grid-template-columns:100px 1fr 20%;grid-auto-flow:column dense;grid-auto-rows:minmax(10px, auto)",
    );
    assert_eq!(m.style.grid_template_columns.len(), 3);
    let GridTemplateComponent::Single(t0) = m.style.grid_template_columns[0] else {
        panic!("single")
    };
    assert_eq!(t0.min, MinTrackSizingFunction::length(100.0));
    assert_eq!(t0.max, MaxTrackSizingFunction::length(100.0));
    let GridTemplateComponent::Single(t1) = m.style.grid_template_columns[1] else {
        panic!("single")
    };
    assert_eq!(t1.max, MaxTrackSizingFunction::fr(1.0));
    assert_eq!(m.style.grid_auto_flow, GridAutoFlow::ColumnDense);
    assert_eq!(m.style.grid_auto_rows.len(), 1);
    assert_eq!(
        m.style.grid_auto_rows[0].min,
        MinTrackSizingFunction::length(10.0)
    );
    let m = map("grid-template-columns:repeat(3, 1fr)");
    assert!(matches!(
        m.style.grid_template_columns[0],
        GridTemplateComponent::Repeat(_)
    ));
    assert!(
        try_map(
            "grid-template-columns:[a 1fr",
            &TokenMap::new(),
            ParentCtx::DEFINITE
        )
        .is_err()
    );
}

// frob:tests map_declarations
#[test]
fn prop_grid_spans_and_lines() {
    let m = map("grid-column:1 / span 2;grid-row:3");
    assert_eq!(m.style.grid_column.start, GridPlacement::from_line_index(1));
    assert_eq!(m.style.grid_column.end, GridPlacement::from_span(2));
    assert_eq!(m.style.grid_row.start, GridPlacement::from_line_index(3));
    assert_eq!(m.style.grid_row.end, GridPlacement::Auto);
}

// frob:tests map_declarations
#[test]
fn prop_grid_spans_and_lines_part_2() {
    let m = map("grid-column:span 3;grid-row-end:-1");
    assert_eq!(m.style.grid_column.start, GridPlacement::from_span(3));
    assert_eq!(m.style.grid_row.end, GridPlacement::from_line_index(-1));
}

// frob:tests map_declarations
#[test]
fn edge_min_above_max_resolves_to_min() {
    let m = map("min-width:300px;max-width:100px");
    assert_eq!(m.style.min_size.width, LengthPercentageAuto::length(300.0));
    assert_eq!(m.style.max_size.width, LengthPercentageAuto::length(300.0));
    assert_eq!(kinds(&m), vec![FindingKind::MinExceedsMax]);
}

// frob:tests map_declarations
#[test]
fn edge_percent_under_indefinite_parent_is_auto() {
    let m = try_map("width:50%;height:50%", &TokenMap::new(), INDEFINITE).expect("maps");
    assert_eq!(
        m.style.size,
        Size {
            width: Dimension::auto(),
            height: Dimension::auto()
        }
    );
    assert_eq!(
        kinds(&m),
        vec![
            FindingKind::PercentUnderIndefiniteParent,
            FindingKind::PercentUnderIndefiniteParent
        ]
    );
}

// frob:tests map_declarations
#[test]
fn edge_percent_under_indefinite_parent_is_auto_part_2() {
    let m = try_map(
        "width:50%",
        &TokenMap::new(),
        ParentCtx {
            width_definite: true,
            height_definite: false,
        },
    )
    .expect("maps");
    assert_eq!(m.style.size.width, Dimension::percent(0.5));
}

// frob:tests map_declarations
#[test]
fn edge_percent_height_needs_definite_parent_height() {
    let outer = map("width:100px");
    assert!(outer.child_ctx.width_definite);
    assert!(!outer.child_ctx.height_definite);
    let m = try_map("height:50%", &TokenMap::new(), outer.child_ctx).expect("maps");
    assert_eq!(m.style.size.height, Dimension::auto());
    let outer = map("width:100px;height:40px");
    assert!(outer.child_ctx.height_definite);
}

// frob:tests map_declarations
#[test]
fn edge_aspect_ratio_ignored_with_width_and_height() {
    let m = map("width:100px;height:50px;aspect-ratio:2");
    assert_eq!(m.style.aspect_ratio, None);
    assert_eq!(kinds(&m), vec![FindingKind::AspectRatioIgnored]);
}

// frob:tests map_declarations
#[test]
fn edge_aspect_ratio_ignored_with_width_and_height_part_2() {
    let m = map("width:100px;aspect-ratio:2");
    assert_eq!(m.style.aspect_ratio, Some(2.0));
}

// frob:tests map_declarations
#[test]
fn edge_negative_padding_and_gap_are_findings() {
    let m = map("padding:-4px;gap:-2px;border-width:-1px");
    assert_eq!(m.style.padding.top, LengthPercentage::length(0.0));
    assert_eq!(m.style.gap.width, LengthPercentage::length(0.0));
    assert_eq!(m.style.border.left, LengthPercentage::length(0.0));
    assert!(kinds(&m).iter().all(|k| *k == FindingKind::NegativeValue));
    assert_eq!(m.findings.len(), 4 + 1 + 4);
}

// frob:tests map_declarations
#[test]
fn edge_negative_padding_and_gap_are_findings_part_2() {
    let m = map("width:-5px;flex-grow:-1");
    assert_eq!(m.style.size.width, Dimension::auto());
    assert!(m.style.flex_grow.abs() < f32::EPSILON);
}

// frob:tests TokenMap.insert
// frob:tests map_declarations
#[test]
fn edge_undefined_token_names_element_and_line() {
    let err = try_map(
        "width:var(--missing)",
        &TokenMap::new(),
        ParentCtx::DEFINITE,
    )
    .expect_err("fails");
    assert_eq!(
        err,
        StyleError::UndefinedToken {
            element: "box".into(),
            line: 7,
            property: "width".into(),
            token: "--missing".into(),
        }
    );
    let text = err.to_string();
    assert!(text.contains("box") && text.contains("line 7") && text.contains("--missing"));
}

// frob:tests TokenMap.insert
// frob:tests map_declarations
#[test]
fn tokens_resolve_nested_and_fallback() {
    let mut t = TokenMap::new();
    t.insert("--gap", "var(--unit)");
    t.insert("--unit", "8px");
    let m = try_map(
        "padding:var(--gap);width:var(--nope, 40px)",
        &t,
        ParentCtx::DEFINITE,
    )
    .expect("maps");
    assert_eq!(m.style.padding.left, LengthPercentage::length(8.0));
    assert_eq!(m.style.size.width, Dimension::length(40.0));
}

// frob:tests map_declarations
#[test]
fn tokens_cycle_is_an_error() {
    let t = TokenMap::from_pairs([("--a", "var(--b)"), ("--b", "var(--a)")]);
    let err = try_map("width:var(--a)", &t, ParentCtx::DEFINITE).expect_err("cycle");
    assert!(matches!(err, StyleError::TokenCycle { .. }));
}

// frob:tests map_declarations
#[test]
fn bad_values_are_typed_errors_not_panics() {
    for css in [
        "display:inline",
        "width:12",
        "gap:1px 2px 3px",
        "flex:1 2 3 4",
        "width:NaNpx",
        "grid-column:0",
    ] {
        let r = try_map(css, &TokenMap::new(), ParentCtx::DEFINITE);
        assert!(matches!(r, Err(StyleError::BadValue { .. })), "{css}");
    }
}

// frob:tests map_declarations
#[test]
fn unmapped_layout_property_is_a_finding() {
    let m = map("grid-template:\"a b\";color:red");
    assert_eq!(kinds(&m), vec![FindingKind::UnmappedProperty]);
}

// frob:tests map_declarations
#[test]
fn display_none_sets_hidden() {
    let m = map("display:none");
    assert!(m.hidden);
    assert_eq!(m.style.display, Display::None);
    assert!(!map("display:flex").hidden);
}

// frob:tests map_declarations
#[test]
fn place_items_sets_both_axes() {
    let m = map("place-items:center start");
    assert_eq!(m.style.align_items, AlignItems::CENTER);
    assert_eq!(m.style.justify_items, AlignItems::START);
    assert!(m.findings.is_empty());
}

// frob:tests map_declarations
#[test]
fn place_self_one_value_sets_both_axes() {
    let m = map("place-self:end");
    assert_eq!(m.style.align_self, Some(AlignItems::END));
    assert_eq!(m.style.justify_self, Some(AlignItems::END));
}

// frob:tests map_declarations
#[test]
fn place_content_sets_both_axes() {
    let m = map("place-content:center space-between");
    assert_eq!(m.style.align_content, AlignContent::CENTER);
    assert_eq!(m.style.justify_content, AlignContent::SPACE_BETWEEN);
}

// frob:tests map_declarations
#[test]
fn width_keywords_map_to_intrinsic_dimensions() {
    let m = map("width:min-content;height:fit-content");
    assert_eq!(m.style.size.width, Dimension::min_content());
    assert_eq!(m.style.size.height, Dimension::fit_content());
    assert!(m.findings.is_empty());
}

// frob:tests map_declarations
#[test]
fn later_width_length_overrides_keyword() {
    let m = map("width:max-content;width:40px");
    assert_eq!(m.style.size.width, Dimension::length(40.0));
}

// frob:tests map_declarations
#[test]
fn min_width_keyword_is_bad_value() {
    let r = try_map(
        "min-width:min-content",
        &TokenMap::new(),
        ParentCtx::DEFINITE,
    );
    assert!(matches!(r, Err(StyleError::BadValue { .. })));
}

// frob:tests map_declarations
#[test]
fn order_is_mapped() {
    assert_eq!(map("order:-2").order, -2);
    assert_eq!(map("color:red").order, 0);
}

// frob:tests map_declarations
#[test]
fn order_non_integer_is_bad_value() {
    let r = try_map("order:1.5", &TokenMap::new(), ParentCtx::DEFINITE);
    assert!(matches!(r, Err(StyleError::BadValue { .. })));
}

// frob:tests map_declarations
#[test]
fn template_areas_map_rectangles() {
    let m = map("grid-template-areas:\"h h\" \"s c\"");
    let a = m.style.grid_template_areas.expect("areas");
    assert_eq!((a.row_count, a.column_count), (2, 2));
    let h = a.areas.iter().find(|x| x.name == "h").expect("h");
    assert_eq!(
        (h.row_start, h.row_end, h.column_start, h.column_end),
        (1, 2, 1, 3)
    );
    assert!(m.findings.is_empty());
}

// frob:tests map_declarations
#[test]
fn template_areas_non_rectangle_is_bad_value() {
    let r = try_map(
        "grid-template-areas:\"a b\" \"b a\"",
        &TokenMap::new(),
        ParentCtx::DEFINITE,
    );
    assert!(matches!(r, Err(StyleError::BadValue { .. })));
}

// frob:tests map_declarations
#[test]
fn template_areas_ragged_rows_are_bad_value() {
    let r = try_map(
        "grid-template-areas:\"a b\" \"c\"",
        &TokenMap::new(),
        ParentCtx::DEFINITE,
    );
    assert!(matches!(r, Err(StyleError::BadValue { .. })));
}

// frob:tests map_declarations
#[test]
fn grid_area_name_places_all_edges() {
    let m = map("grid-area:main");
    let n = GridPlacement::NamedLine("main".to_owned(), 0);
    assert_eq!(m.style.grid_row.start, n);
    assert_eq!(m.style.grid_row.end, n);
    assert_eq!(m.style.grid_column.start, n);
    assert_eq!(m.style.grid_column.end, n);
}

// frob:tests map_declarations
#[test]
fn grid_area_numeric_four_values() {
    let m = map("grid-area:1 / 2 / 3 / 4");
    assert_eq!(m.style.grid_row.start, GridPlacement::from_line_index(1));
    assert_eq!(m.style.grid_column.start, GridPlacement::from_line_index(2));
    assert_eq!(m.style.grid_row.end, GridPlacement::from_line_index(3));
    assert_eq!(m.style.grid_column.end, GridPlacement::from_line_index(4));
}

// frob:tests map_declarations
#[test]
fn named_lines_in_track_lists() {
    let m = map("grid-template-columns:[a] 10px [b c] 20px [d]");
    assert_eq!(m.style.grid_template_columns.len(), 2);
    let names = &m.style.grid_template_column_names;
    assert_eq!(names.len(), 3);
    assert_eq!(names[0], vec!["a".to_owned()]);
    assert_eq!(names[1], vec!["b".to_owned(), "c".to_owned()]);
    assert_eq!(names[2], vec!["d".to_owned()]);
}

// frob:tests map_declarations
#[test]
fn named_lines_beside_repeat_are_bad_value() {
    let r = try_map(
        "grid-template-columns:[a] repeat(2, 10px)",
        &TokenMap::new(),
        ParentCtx::DEFINITE,
    );
    assert!(matches!(r, Err(StyleError::BadValue { .. })));
}

// frob:tests map_declarations
#[test]
fn named_line_placements() {
    let m = map("grid-column:a / span 2 b;grid-row:c 2 / span d");
    assert_eq!(
        m.style.grid_column.start,
        GridPlacement::NamedLine("a".to_owned(), 0)
    );
    assert_eq!(
        m.style.grid_column.end,
        GridPlacement::NamedSpan("b".to_owned(), 2)
    );
    assert_eq!(
        m.style.grid_row.start,
        GridPlacement::NamedLine("c".to_owned(), 2)
    );
    assert_eq!(
        m.style.grid_row.end,
        GridPlacement::NamedSpan("d".to_owned(), 1)
    );
}

// frob:tests map_declarations
#[test]
fn line_names_split_on_unicode_space_keep_the_tracks_after_them() {
    let m = map("grid-template-columns:[a\u{a0}b] 10px 20px");
    assert_eq!(m.style.grid_template_columns.len(), 2);
    let names = &m.style.grid_template_column_names;
    assert_eq!(names[0], vec!["a".to_owned(), "b".to_owned()]);
}

// frob:tests map_declarations
#[test]
fn a_huge_area_rectangle_does_not_overflow_the_cell_count() {
    let row = format!("\"{}\" ", ["a"; 300].join(" "));
    let m = map(&format!("grid-template-areas:{}", row.repeat(300)));
    let a = m.style.grid_template_areas.expect("areas");
    assert_eq!(a.areas.len(), 1);
    assert_eq!(a.row_count, 300);
    assert_eq!(a.column_count, 300);
}

// frob:tests map_declarations
#[test]
fn an_overflowing_rem_length_is_a_bad_value() {
    let r = try_map("width:3e38rem", &TokenMap::new(), ParentCtx::DEFINITE);
    assert!(matches!(r, Err(StyleError::BadValue { .. })));
}

// frob:tests crates/crunk-layout/src/style/map.rs::map_declarations
#[test]
fn a_repeat_count_that_expands_past_the_track_limit_is_a_bad_value() {
    for css in [
        "grid-template-columns:repeat(65535, 1px)",
        "grid-template-rows:repeat(600, 1px 1px)",
    ] {
        let err = try_map(css, &TokenMap::new(), ParentCtx::DEFINITE).unwrap_err();
        assert!(matches!(err, StyleError::BadValue { .. }), "{css}");
    }
}

// frob:tests crates/crunk-layout/src/style/map.rs::map_declarations
#[test]
fn a_repeat_count_within_the_track_limit_still_maps() {
    let m = map("grid-template-columns:repeat(1000, 1px)");
    assert_eq!(m.style.grid_template_columns.len(), 1);
}

// frob:tests crates/crunk-layout/src/style/map.rs::map_declarations
#[test]
fn a_grid_span_or_line_past_the_track_limit_is_a_bad_value() {
    for css in [
        "grid-column:span 65535",
        "grid-row:30000",
        "grid-column:1 / -5000",
        "grid-column:a span 2000",
    ] {
        let err = try_map(css, &TokenMap::new(), ParentCtx::DEFINITE).unwrap_err();
        assert!(matches!(err, StyleError::BadValue { .. }), "{css}");
    }
}

// frob:tests TokenMap.substitute
// frob:tests map_declarations
#[test]
fn doubling_token_aliases_are_a_bad_value_not_gigabytes_of_text() {
    let mut t = TokenMap::new();
    t.insert("--a0", "8px 8px 8px 8px");
    for i in 1..=30 {
        t.insert(
            format!("--a{i}"),
            format!("var(--a{p}) var(--a{p})", p = i - 1),
        );
    }
    let r = try_map("padding:var(--a30)", &t, ParentCtx::DEFINITE);
    let Err(StyleError::BadValue { reason, .. }) = r else {
        panic!("expected a bad value");
    };
    assert!(reason.contains("1 MiB"), "{reason}");
    assert_eq!(t.substitute("var(--a30)"), None);
    assert_eq!(t.substitute("var(--a3)").map(|s| s.len()), Some(8 * 15 + 7));
}

// frob:tests map_declarations
#[test]
fn a_grid_template_areas_past_the_track_cap_is_a_bad_value() {
    let wide = format!("\"{}\"", ["a"; 1_001].join(" "));
    let tall = "\"a\" ".repeat(1_001);
    for css in [
        format!("grid-template-areas:{wide}"),
        format!("grid-template-areas:{tall}"),
    ] {
        let r = try_map(&css, &TokenMap::new(), ParentCtx::DEFINITE);
        assert!(
            matches!(r, Err(StyleError::BadValue { .. })),
            "{}",
            css.len()
        );
    }
}
