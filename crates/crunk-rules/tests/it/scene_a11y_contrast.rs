//! CONTRAST002, A11Y001, A11Y002 and the HTML-scene LAYOUT003/005 beyond the rule pages: tokens,
//! modes, translucency, unresolvable backdrops, names from labels, heading order and clipping.

// frob:ticket 01M8MRHBRBN718TS73CWDWDRSK

use crate::support;

use crunk_rules::rules::a11y001::A11y001;
use crunk_rules::rules::a11y002::A11y002;
use crunk_rules::rules::contrast002::Contrast002;
use crunk_rules::rules::layout003::Layout003;
use crunk_rules::rules::layout005::Layout005;
use gob_rules::Finding;

const FILE: &str = "design/scenes/home.scene.html";

/// The messages `R` reports for the scene `text` under the default preset.
fn messages<R: gob_rules::RepoRule<support::Project> + Default>(text: &str) -> Vec<String> {
    let host = support::project(FILE, text, None);
    let findings: Vec<Finding> = support::run::<R>(&host);
    findings.into_iter().map(|f| f.message).collect()
}

/// The default preset plus a dark mode that makes the ink as pale as the paper.
fn dark_spec() -> String {
    format!(
        "{}\n[palette.modes.dark]\nink = \"#f0f0f0\"\npaper = \"#fafaf7\"\n",
        support::DEFAULT_SPEC
    )
}

// frob:tests crates/crunk-rules/src/contrast/scene.rs::measure_scene
// frob:tests crates/crunk-rules/src/contrast/scene.rs::TextPair.fails
// frob:tests crates/crunk-layout/src/style/tokens.rs::TokenMap.substitute
// frob:tests crates/crunk-rules/src/rules/contrast002.rs::Contrast002
#[test]
fn contrast002_reads_a_token_through_var() {
    let m = messages::<Contrast002>(
        "<p data-id=\"a\" style=\"color:var(--color-paper);background:var(--color-paper)\">Hi</p>\n",
    );
    assert_eq!(m.len(), 1, "{m:?}");
    assert!(m[0].contains("contrast 1.00"), "{m:?}");
}

// frob:tests crates/crunk-rules/src/rules/contrast002.rs::Contrast002
#[test]
fn contrast002_composites_a_translucent_colour_over_the_backdrop() {
    let m = messages::<Contrast002>(
        "<div data-id=\"r\" style=\"background:#ffffff\"><p data-id=\"a\" style=\"color:rgba(0,0,0,0.2)\">Hi</p></div>\n",
    );
    assert_eq!(m.len(), 1, "{m:?}");
}

// frob:tests crates/crunk-rules/src/rules/contrast002.rs::Contrast002
#[test]
fn contrast002_inherits_the_colour_down_the_tree() {
    let m = messages::<Contrast002>(
        "<div data-id=\"r\" style=\"color:#bbbbbb\"><p data-id=\"a\">Hi</p></div>\n",
    );
    assert_eq!(m.len(), 1, "{m:?}");
    assert!(m[0].contains("data-id 'a'"), "{m:?}");
}

// frob:tests crates/crunk-rules/src/rules/contrast002.rs::Contrast002
#[test]
fn contrast002_judges_bold_18_66px_text_as_large() {
    let clean = messages::<Contrast002>(
        "<p data-id=\"a\" style=\"color:#808080;font-size:19px;font-weight:700\">Hi</p>\n",
    );
    assert!(clean.is_empty(), "{clean:?}");
    let fires =
        messages::<Contrast002>("<p data-id=\"a\" style=\"color:#808080;font-size:19px\">Hi</p>\n");
    assert_eq!(fires.len(), 1, "{fires:?}");
}

// frob:tests crates/crunk-rules/src/rules/contrast002.rs::Contrast002
#[test]
fn contrast002_does_not_guess_over_an_image_or_gradient() {
    let host = support::project(
        FILE,
        "<div data-id=\"r\" style=\"background:linear-gradient(red, blue)\"><p data-id=\"a\" style=\"color:#ffffff\">Hi</p></div>\n",
        None,
    );
    let found: Vec<Finding> = support::run::<Contrast002>(&host);
    assert!(
        found.iter().all(|f| !f.message.contains("below the")),
        "{found:?}"
    );
}

// frob:tests crates/crunk-rules/src/rules/contrast002.rs::Contrast002
#[test]
fn contrast002_skips_disabled_and_hidden_text() {
    let m = messages::<Contrast002>(
        "<button data-id=\"a\" disabled style=\"color:#eeeeee\">Hi</button><p data-id=\"b\" style=\"color:#eeeeee;display:none\">Hi</p>\n",
    );
    assert!(m.is_empty(), "{m:?}");
}

// frob:tests crates/crunk-rules/src/contrast/scene.rs::measure_scene
// frob:tests crates/crunk-rules/src/rules/contrast002.rs::Contrast002
#[test]
fn contrast002_judges_a_visible_child_of_a_hidden_parent() {
    let m = messages::<Contrast002>(
        "<div data-id=\"r\" style=\"visibility:hidden\"><p data-id=\"a\" style=\"visibility:visible;color:#eeeeee\">Hi</p></div>
",
    );
    assert_eq!(m.len(), 1, "{m:?}");
}

// frob:tests crates/crunk-rules/src/contrast/scene.rs::measure_scene
// frob:tests crates/crunk-rules/src/rules/contrast002.rs::Contrast002
#[test]
fn contrast002_never_judges_a_child_of_a_display_none_parent() {
    let m = messages::<Contrast002>(
        "<div data-id=\"r\" style=\"display:none\"><p data-id=\"a\" style=\"visibility:visible;color:#eeeeee\">Hi</p></div>
",
    );
    assert!(m.is_empty(), "{m:?}");
}

// frob:tests crates/crunk-rules/src/scene_docs.rs::SceneDocFacts.tokens_in
// frob:tests crates/crunk-rules/src/rules/contrast002.rs::Contrast002
#[test]
fn contrast002_judges_each_palette_mode() {
    let host = support::project_with_spec(
        &dark_spec(),
        FILE,
        "<p data-id=\"a\" style=\"color:var(--color-ink);background:var(--color-paper)\">Hi</p>\n",
    );
    let found: Vec<Finding> = support::run::<Contrast002>(&host);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].message.contains("dark"), "{found:?}");
}

// frob:tests crates/crunk-rules/src/rules/contrast002.rs::Contrast002
#[test]
fn contrast002_is_quiet_with_no_scene_documents() {
    let host = support::project("design/other.txt", "x", None);
    let found: Vec<Finding> = support::run::<Contrast002>(&host);
    assert!(found.is_empty());
}

// frob:tests crates/crunk-rules/src/rules/a11y001.rs::A11y001
#[test]
fn a11y001_accepts_a_label_for_and_a_wrapping_label() {
    let m = messages::<A11y001>(
        "<label for=\"n\">Name</label><input id=\"n\" type=\"text\"><label>Email <input type=\"text\"></label>\n",
    );
    assert!(m.is_empty(), "{m:?}");
}

// frob:tests crates/crunk-rules/src/rules/a11y001.rs::A11y001
#[test]
fn a11y001_does_not_take_a_name_from_an_empty_label() {
    let m = messages::<A11y001>(
        "<label data-id=\"l\" for=\"q\"></label><input data-id=\"q\" id=\"q\" type=\"text\">
",
    );
    assert_eq!(m.len(), 1, "{m:?}");
}

// frob:tests crates/crunk-rules/src/rules/a11y001.rs::A11y001
#[test]
fn a11y001_does_not_judge_a_control_inside_an_aria_hidden_container() {
    let m = messages::<A11y001>(
        "<div data-id=\"r\" aria-hidden=\"true\"><button data-id=\"b\"></button></div>
",
    );
    assert!(m.is_empty(), "{m:?}");
}

// frob:tests crates/crunk-rules/src/rules/a11y001.rs::A11y001
#[test]
fn a11y001_takes_a_name_from_a_descendant() {
    let m = messages::<A11y001>(
        "<button data-id=\"b\"><span>Save</span></button><a data-id=\"l\" href=\"/x\"><img src=\"a.png\" alt=\"Home\"></a>\n",
    );
    assert!(m.is_empty(), "{m:?}");
}

// frob:tests crates/crunk-rules/src/rules/a11y001.rs::A11y001
#[test]
fn a11y001_fires_on_an_unlabelled_input_and_a_bare_link() {
    let m = messages::<A11y001>(
        "<input data-id=\"i\" type=\"text\"><a data-id=\"l\" href=\"/x\"></a><input type=\"hidden\">\n",
    );
    assert_eq!(m.len(), 2, "{m:?}");
}

// frob:tests crates/crunk-rules/src/rules/a11y002.rs::A11y002
#[test]
fn a11y002_fires_on_a_second_h1_but_allows_climbing_back() {
    let m = messages::<A11y002>("<h1>A</h1><h2>B</h2><h3>C</h3><h2>D</h2><h1>E</h1>\n");
    assert_eq!(m.len(), 1, "{m:?}");
    assert!(m[0].contains("second <h1>"), "{m:?}");
}

// frob:tests crates/crunk-rules/src/rules/a11y002.rs::A11y002
#[test]
fn a11y002_lets_the_first_heading_start_anywhere() {
    let m = messages::<A11y002>("<h3>A</h3><h4>B</h4>\n");
    assert!(m.is_empty(), "{m:?}");
}

// frob:tests crates/crunk-layout/src/findings.rs::clipped_by_viewport
// frob:tests crates/crunk-rules/src/host.rs::missing_any_scene_inputs
// frob:tests crates/crunk-rules/src/host.rs::any_scene_subjects
// frob:tests crates/crunk-rules/src/rules/layout003.rs::Layout003
#[test]
fn layout003_reads_html_scenes_at_the_solver_viewport() {
    let fires = messages::<Layout003>(
        "<div data-id=\"root\" style=\"width:400px;height:300px\"><div data-id=\"wide\" style=\"width:1500px;height:20px\"></div></div>\n",
    );
    assert!(fires.iter().any(|m| m.contains("wide")), "{fires:?}");
}

// frob:tests crates/crunk-layout/src/focus.rs::is_target
// frob:tests crates/crunk-rules/src/rules/layout005.rs::Layout005
#[test]
fn layout005_sizes_an_html_link_and_a_tabindex_target() {
    let m = messages::<Layout005>(
        "<div data-id=\"root\" style=\"width:400px;height:300px\"><a data-id=\"l\" href=\"/x\" style=\"display:block;width:10px;height:10px\">x</a><div data-id=\"t\" tabindex=\"0\" style=\"width:10px;height:10px\"></div></div>\n",
    );
    assert_eq!(m.len(), 2, "{m:?}");
}

// frob:tests crates/crunk-rules/src/rules/a11y001.rs::A11y001
#[test]
fn a11y001_carries_aria_hidden_and_a_wrapping_label_down_several_levels() {
    let hidden = messages::<A11y001>(
        "<div aria-hidden=\"true\"><div><section><button data-id=\"b\"></button></section></div></div>\n",
    );
    assert!(hidden.is_empty(), "{hidden:?}");
    let wrapped = messages::<A11y001>(
        "<label>Email <div><span><input data-id=\"i\" type=\"text\"></span></div></label>\n",
    );
    assert!(wrapped.is_empty(), "{wrapped:?}");
    let bare = messages::<A11y001>(
        "<label><div><span><input data-id=\"i\" type=\"text\"></span></div></label>\n",
    );
    assert_eq!(bare.len(), 1, "{bare:?}");
}

// frob:tests crates/crunk-rules/src/rules/a11y001.rs::A11y001
#[test]
fn a11y001_judges_a_deeply_nested_scene_without_failing() {
    let depth = 200;
    let text = format!(
        "{}<button data-id=\"b\"></button>{}\n",
        "<div>".repeat(depth),
        "</div>".repeat(depth)
    );
    let m = messages::<A11y001>(&text);
    assert_eq!(m.len(), 1, "{m:?}");
}

// frob:ticket 01M963MBKZR1WT5HS9PEYTJMV3
// frob:tests crates/crunk-rules/src/contrast/scene.rs::measure_scene
#[test]
fn contrast002_fades_text_and_backdrop_by_css_opacity() {
    let m = messages::<Contrast002>(
        "<div data-id=\"r\" style=\"background:#ffffff\"><p data-id=\"a\" style=\"color:#555555;opacity:.4\">Hi</p></div>\n",
    );
    assert_eq!(m.len(), 1, "{m:?}");
    let ok = messages::<Contrast002>(
        "<div data-id=\"r\" style=\"background:#ffffff\"><p data-id=\"a\" style=\"color:#555555;opacity:1\">Hi</p></div>\n",
    );
    assert!(ok.is_empty(), "{ok:?}");
}

// frob:ticket 01M963N7EB4DC6XKTGGA6Q3VNV
// frob:tests crates/crunk-layout/src/focus.rs::is_target
// frob:tests crates/crunk-layout/src/focus.rs::is_inline_in_text
// frob:tests crates/crunk-rules/src/rules/layout005.rs::Layout005
#[test]
fn layout005_exempts_a_negative_tabindex_and_a_link_inside_a_sentence() {
    let m = messages::<Layout005>(
        "<div data-id=\"root\" style=\"width:400px;height:300px\"><div data-id=\"t\" tabindex=\"-1\" style=\"width:10px;height:10px\"></div><p data-id=\"p\" style=\"width:300px;height:40px\">See <a data-id=\"l\" href=\"/x\" style=\"width:10px;height:10px\">this</a> page</p></div>\n",
    );
    assert!(m.is_empty(), "{m:?}");
}

// frob:ticket 01M97DRZW5BQCXSHPSS5E5YTZ1
// frob:tests crates/crunk-rules/src/rules/layout005.rs::spaced_apart
// frob:tests crates/crunk-rules/src/rules/layout005.rs::fire_if_small
#[test]
fn layout005_spares_an_isolated_undersized_target_but_not_a_crowded_one() {
    let isolated = messages::<Layout005>(
        "<div data-id=\"root\" style=\"width:400px;height:300px\"><button data-id=\"b\" style=\"position:absolute;left:100px;top:100px;width:20px;height:20px\"></button></div>\n",
    );
    assert!(isolated.is_empty(), "{isolated:?}");
    let crowded = messages::<Layout005>(
        "<div data-id=\"root\" style=\"width:400px;height:300px\"><button data-id=\"a\" style=\"position:absolute;left:100px;top:100px;width:20px;height:20px\"></button><button data-id=\"b\" style=\"position:absolute;left:122px;top:100px;width:20px;height:20px\"></button></div>\n",
    );
    assert_eq!(crowded.len(), 2, "{crowded:?}");
}
