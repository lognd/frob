//! Behaviour of the fix checks (GRL015; docs/design/shared/grl-spec.md section 8).

use gob_plan::check::{Code, Tier, check_file_as};
use gob_plan::grl::parse;
use gob_text::FileInterner;

const EXAMPLES: &str = "  example fire \"\"\"\n    x\n  \"\"\"\n  example clean \"\"\"\n    y\n  \"\"\"\n  explain \"\"\"\n    e\n\n    ## Remedy\n    r\n  \"\"\"\n";

fn codes(body: &str, tier: Tier) -> Vec<Code> {
    let src = format!("rule NOPE999 \"t\" {{\n  lang rust\n{body}\n{EXAMPLES}}}\n");
    let parsed = parse(FileInterner::new().intern("t.grl"), &src);
    assert!(parsed.is_ok(), "{:?}\n{src}", parsed.errors);
    check_file_as(&parsed.file, None, tier)
        .iter()
        .filter_map(|d| d.code)
        .collect()
}

// frob:ticket 01M3ZX7ECR0R91Q5R2T16R03NG
// frob:tests crates/gob-plan/src/check/mod.rs::check_file_as
#[test]
fn a_fix_without_applicability_is_grl015() {
    let bare = "  find d: call\n  report d \"m\"\n  fix d -> `x`";
    assert_eq!(codes(bare, Tier::Plugin), [Code::Grl015]);
    assert_eq!(codes(bare, Tier::Std), [Code::Grl015]);
    let ok = "  find d: call\n  report d \"m\"\n  fix d -> `x` [machine]";
    assert!(codes(ok, Tier::Plugin).is_empty());
    let manual = "  find d: call\n  report d \"m\"\n  fix manual \"do it by hand\"";
    assert!(codes(manual, Tier::Plugin).is_empty());
}

// frob:ticket 01M3ZX7ECR0R91Q5R2T16R03NG
// frob:tests crates/gob-plan/src/check/mod.rs::check_file_as
#[test]
fn a_host_fix_is_std_only() {
    let host = "  find d: call\n  report d \"m\"\n  fix host add_grant(d) [has-placeholders]";
    assert_eq!(codes(host, Tier::Plugin), [Code::Grl015]);
    assert!(codes(host, Tier::Std).is_empty());
}

// frob:ticket 01M3ZX7ECR0R91Q5R2T16R03NG
// frob:tests crates/gob-plan/src/check/mod.rs::check_file_as
#[test]
fn a_plugin_fix_outside_the_report_target_is_grl015_but_std_may() {
    let wide = "  find d: call\n  find f: function\n  report d \"m\"\n  fix f -> `x` [machine]";
    assert_eq!(codes(wide, Tier::Plugin), [Code::Grl015]);
    assert!(codes(wide, Tier::Std).is_empty());
}

// frob:ticket 01M3ZX7ECR0R91Q5R2T16R03NG
// frob:tests crates/gob-plan/src/check/mod.rs::check_file_as
#[test]
fn a_plugin_fix_outside_the_report_target_is_grl015_but_std_may_part_2() {
    let del = "  find d: call\n  find f: function\n  report d \"m\"\n  fix delete f [machine]";
    assert_eq!(codes(del, Tier::Plugin), [Code::Grl015]);
}

// frob:ticket 01M3ZX7ECR0R91Q5R2T16R03NG
// frob:tests crates/gob-plan/src/check/mod.rs::check_file_as
#[test]
fn a_plugin_fix_outside_the_report_target_is_grl015_but_std_may_part_3() {
    let inside = "  find d: call\n  report d \"m\"\n  fix after d -> `x` [machine]";
    assert!(codes(inside, Tier::Plugin).is_empty());
}

const TWO: &str = "  find d: call\n  report d \"m\"\n";

// frob:ticket 01MADZH0ZFZ73REJBQZ536FA8X
// frob:tests crates/gob-plan/src/check/fix_linear.rs::check_rule
#[test]
fn two_different_machine_replacements_of_one_place_are_grl029() {
    let body = format!("{TWO}  fix d -> `a` [machine]\n  fix d -> `b` [machine]");
    assert_eq!(codes(&body, Tier::Plugin), [Code::Grl029]);
}

// frob:ticket 01MAEJB8BZZ2ZWC21R1RCMNEEQ
// frob:tests crates/gob-plan/src/check/fix_linear.rs::check_rule
#[test]
fn a_machine_replacement_and_a_delete_of_one_place_are_grl029() {
    let del = format!("{TWO}  fix d -> `a` [machine]\n  fix delete d [machine]");
    assert_eq!(codes(&del, Tier::Plugin), [Code::Grl029]);
}

// frob:ticket 01MAEJB8BZZ2ZWC21R1RCMNEEQ
// frob:tests crates/gob-plan/src/check/fix_linear.rs::check_rule
#[test]
fn two_different_machine_insertions_at_one_place_are_grl029() {
    let ins = format!("{TWO}  fix before d -> `a` [machine]\n  fix before d -> `b` [machine]");
    assert_eq!(codes(&ins, Tier::Plugin), [Code::Grl029]);
}

// frob:ticket 01MADZH0ZFZ73REJBQZ536FA8X
// frob:tests crates/gob-plan/src/check/fix_linear.rs::check_rule
#[test]
fn fixes_of_different_places_or_tiers_do_not_clash() {
    let around = format!(
        "{TWO}  fix before d -> `a` [machine]\n  fix after d -> `b` [machine]\n  fix d -> `c` [machine]"
    );
    assert!(codes(&around, Tier::Plugin).is_empty());
    let shown = format!("{TWO}  fix d -> `a` [machine]\n  fix d -> `b` [maybe-incorrect]");
    assert!(codes(&shown, Tier::Plugin).is_empty());
    let same = format!("{TWO}  fix d -> `a` [machine]\n  fix d -> `a` [machine]");
    assert!(codes(&same, Tier::Plugin).is_empty());
}

// frob:ticket 01MADZH0ZFZ73REJBQZ536FA8X
// frob:tests crates/gob-plan/src/check/fix_linear.rs::repeated
#[test]
fn a_machine_fix_using_a_capture_twice_is_not_linear() {
    let two = "  find d: `f($X)`\n  report d \"m\"\n  fix d -> `g($X, $X)` [machine]";
    assert_eq!(codes(two, Tier::Plugin), [Code::Grl029]);
    let once = "  find d: `f($X)`\n  report d \"m\"\n  fix d -> `g($X)` [machine]";
    assert!(codes(once, Tier::Plugin).is_empty());
    let review = "  find d: `f($X)`\n  report d \"m\"\n  fix d -> `g($X, $X)` [maybe-incorrect]";
    assert!(codes(review, Tier::Plugin).is_empty());
}
