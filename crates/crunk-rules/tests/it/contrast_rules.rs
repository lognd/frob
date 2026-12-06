//! CONTRAST001 beyond the rule page: the measured ratio in the message, per-role floors, the
//! location and applicability.

// frob:ticket 01M43ATB4X0B56W8T0G8MQFYVM

use crate::support;

use crunk_rules::contrast::measure_roles;
use crunk_rules::mode::Mode;
use crunk_rules::rules::contrast001::Contrast001;
use crunk_values::Color;

fn spec_with(ink: &str, role: &str) -> String {
    crunk_spec::presets::preset("default")
        .expect("default preset")
        .replace("ink = \"#1a1a1a\"", &format!("ink = \"{ink}\""))
        .replace("paper = \"#fafaf7\"", "paper = \"#ffffff\"")
        .replace("body = [\"ink\", \"paper\"]", role)
}

// frob:tests crates/crunk-rules/src/rules/contrast001.rs::Contrast001
#[test]
fn a_pair_just_below_the_floor_fires_with_the_measured_ratio() {
    let ink = "#797979";
    let ratio = Color::parse(ink)
        .expect("ink")
        .contrast_ratio(Color::parse("#ffffff").expect("paper"));
    assert!((4.3..4.5).contains(&ratio), "fixture ratio {ratio}");
    let host = support::project(
        "crunk.toml",
        &spec_with(ink, "body = [\"ink\", \"paper\"]"),
        None,
    );
    let found = support::run::<Contrast001>(&host);
    assert_eq!(found.len(), 1, "{found:?}");
    let want = format!("role \"body\" (ink/paper) contrast {ratio:.2} is below the 4.5 floor");
    assert_eq!(found[0].message, want);
}

// frob:tests crates/crunk-rules/src/rules/contrast001.rs::Contrast001
#[test]
fn a_role_with_its_own_lower_floor_is_judged_against_it() {
    let host = support::project(
        "crunk.toml",
        &spec_with(
            "#797979",
            "body = { pair = [\"ink\", \"paper\"], floor = 3.0 }",
        ),
        None,
    );
    assert!(support::run::<Contrast001>(&host).is_empty());
}

// frob:tests crates/crunk-rules/src/contrast/mod.rs::measure_roles
#[test]
fn measure_roles_reports_ratio_and_floor_per_role() {
    let host = support::project(
        "crunk.toml",
        &spec_with("#000000", "body = [\"ink\", \"paper\"]"),
        None,
    );
    let measured = measure_roles(&host.spec, &Mode::DEFAULT);
    assert_eq!(measured.len(), 4, "body plus the three state roles");
    assert_eq!(measured[0].role, "body");
    assert!(
        (measured[0].ratio - 21.0).abs() < 0.01,
        "{}",
        measured[0].ratio
    );
    assert!(!measured[0].fails());
    assert!((measured[0].floor - 4.5).abs() < f64::EPSILON);
}

// frob:tests crates/crunk-rules/src/rules/contrast001.rs::Contrast001
#[test]
fn the_finding_sits_at_the_start_of_the_spec() {
    let host = support::project(
        "crunk.toml",
        &spec_with("#999999", "body = [\"ink\", \"paper\"]"),
        None,
    );
    let found = support::run::<Contrast001>(&host);
    let span = found[0].span.expect("located in crunk.toml");
    assert_eq!(span.range.start().to_usize(), 0);
}

// frob:ticket 01M963MQ8717X5ZZ96SB14GG3R
// frob:tests crates/crunk-rules/src/contrast/mod.rs::painted_ratio
#[test]
fn a_translucent_palette_colour_is_composited_before_it_is_measured() {
    let host = support::project(
        "crunk.toml",
        &spec_with("#00000066", "body = [\"ink\", \"paper\"]"),
        None,
    );
    let measured = measure_roles(&host.spec, &Mode::DEFAULT);
    assert!(
        (2.7..3.1).contains(&measured[0].ratio),
        "#00000066 on white is about 2.9, not 21: {}",
        measured[0].ratio
    );
    assert_eq!(support::run::<Contrast001>(&host).len(), 1);
}

// frob:ticket 01M963KN0SJQF243SCQ0967T77
// frob:tests crates/crunk-rules/src/contrast/mod.rs::ratio_text
#[test]
fn a_ratio_that_rounds_up_to_its_floor_is_printed_with_enough_digits() {
    use crunk_rules::contrast::ratio_text;
    assert_eq!(ratio_text(4.5, 4.5), "4.50");
    assert_eq!(ratio_text(3.21, 4.5), "3.21");
    let shown = ratio_text(4.499_999_58, 4.5);
    assert!(shown.parse::<f64>().expect("number") < 4.5, "{shown}");
}
