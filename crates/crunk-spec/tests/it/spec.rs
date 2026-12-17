//! Port of the Python `tests/unit/test_spec.py` and INT-01: loading, validation, defaults and
//! the path-base law.

// frob:ticket 01M43ARX764095Q4VWABWXXV5H

use crate::common;

use std::path::{Path, PathBuf};

use common::{detail, err, full, line_of, load, swap, valid_spec, with};
use crunk_spec::table::{Action, ClassCase, OrgModel, TailwindVersion};
use crunk_spec::{
    DesignSpec, Severity, SpecError, SpecErrorKind, catalog, load_spec, load_spec_file, naming,
};
use gob_diagnostics::ExitCode;

// frob:tests crates/crunk-spec/src/load.rs::load_spec
#[test]
fn full_example_loads_every_field() {
    let spec = valid_spec(full());
    assert_eq!(spec.project.css_root, "styles");
    assert_eq!(spec.project.tokens_file, "tokens.css");
    assert!((spec.project.root_font_size - 16.0).abs() < f64::EPSILON);
    assert_eq!(
        spec.palette.keys().collect::<Vec<_>>(),
        ["ink", "paper", "accent", "danger", "warning", "success"],
        "palette keeps declaration order"
    );
    assert_eq!(spec.roles["body"].foreground, "ink");
    assert_eq!(spec.roles["body"].background, "paper");
    assert!(spec.scales.spacing[0].abs() < f64::EPSILON);
    assert_eq!(
        spec.typography.families,
        ["Inter", "system-ui", "sans-serif"]
    );
    assert_eq!(spec.layers["dropdown"], 100);
    assert_eq!(spec.org.class_case, ClassCase::Kebab);
    assert!((spec.lint.fix_tolerance - 0.15).abs() < f64::EPSILON);
    assert!((spec.lint.color_tolerance - 8.0).abs() < f64::EPSILON);
    assert_eq!(spec.tokens_path(), Path::new("/proj/styles/tokens.css"));
    assert_eq!(spec.css_root(), Path::new("/proj/styles"));
}

// frob:tests crates/crunk-spec/src/error.rs::SpecError.code
// frob:tests crates/crunk-spec/src/error.rs::SpecError.class
// frob:tests crates/crunk-spec/src/error.rs::SpecError.exit_code
// frob:tests crates/crunk-spec/src/error.rs::SpecError.kind
#[test]
fn missing_file_is_missing_with_exit_3() {
    let dir = tempfile::tempdir().unwrap();
    let e = load_spec(dir.path()).unwrap_err();
    assert_eq!(e.kind(), SpecErrorKind::Missing);
    assert_eq!(e.code(), "E-NO-CONFIG");
    assert_eq!(e.exit_code(), ExitCode::Refused);
}

#[test]
fn load_spec_reads_the_file_at_root() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("crunk.toml"), full()).unwrap();
    let spec = load_spec(dir.path()).unwrap();
    assert_eq!(spec.root, dir.path());
    let other = dir.path().join("other.toml");
    std::fs::write(&other, full()).unwrap();
    assert!(load_spec_file(&other, Path::new("/elsewhere")).is_ok());
    let missing = load_spec_file(&dir.path().join("nope.toml"), dir.path()).unwrap_err();
    assert_eq!(missing.kind(), SpecErrorKind::Missing);
}

// frob:tests crates/crunk-spec/src/error.rs::SpecError.location
#[test]
fn bad_toml_syntax_is_malformed_with_a_line() {
    let e = err("[project\ncss_root = 'styles'\n");
    assert_eq!(e.kind(), SpecErrorKind::Malformed);
    assert_eq!(e.exit_code(), ExitCode::Usage);
    assert_eq!(e.location().map(|l| l.line), Some(1));
    assert!(e.to_string().starts_with("crunk.toml:1:"), "{e}");
}

// frob:tests crates/crunk-spec/src/error.rs::SpecError
#[test]
fn unknown_top_level_key_names_key_line_and_suggestion() {
    let e = err(&with("[projet]\nx = 1"));
    assert_eq!(e.kind(), SpecErrorKind::Invalid);
    assert_eq!(e.key(), Some("projet"));
    assert_eq!(e.suggestion(), Some("project"));
    assert_eq!(e.exit_code(), ExitCode::Usage);
    let line = full().lines().count() + 2;
    assert_eq!(e.location().map(|l| l.line), Some(line), "{e}");
    assert!(e.to_string().contains("did you mean `project`?"), "{e}");
}

// frob:tests crates/crunk-spec/src/error.rs::SpecError
// frob:tests crates/crunk-spec/src/error.rs::SpecError.key
// frob:tests crates/crunk-spec/src/error.rs::SpecError.suggestion
#[test]
fn unknown_key_in_a_section_names_key_line_and_suggestion() {
    let e = err(&swap("css_root = \"styles\"", "css_rot = \"styles\""));
    assert_eq!(e.key(), Some("css_rot"));
    assert_eq!(e.suggestion(), Some("css_root"));
    assert_eq!(e.location().map(|l| l.line), Some(2));
    assert!(detail(&e).starts_with("[project]"), "{}", detail(&e));
    assert_eq!(e.exit_code(), ExitCode::Usage);
}

#[test]
fn unknown_key_without_a_close_match_has_no_suggestion() {
    let e = err(&swap(
        "css_root = \"styles\"",
        "zzzzzzzzzzzz = 1\ncss_root = \"styles\"",
    ));
    assert_eq!(e.key(), Some("zzzzzzzzzzzz"));
    assert_eq!(e.suggestion(), None);
}

fn unknown_key_in_fixed_table(table: &str) {
    let text = if table == "scales" || table == "typography" || table == "org" {
        swap(&format!("[{table}]\n"), &format!("[{table}]\nbogus = 1\n"))
    } else {
        with(&format!("[{table}]\nbogus = 1"))
    };
    let e = err(&text);
    assert_eq!(e.key(), Some("bogus"), "[{table}]");
    assert!(
        detail(&e).starts_with(&format!("[{table}]")),
        "{}",
        detail(&e)
    );
}

#[test]
fn unknown_key_inside_scales_is_rejected() {
    unknown_key_in_fixed_table("scales");
}

#[test]
fn unknown_key_inside_typography_is_rejected() {
    unknown_key_in_fixed_table("typography");
}

#[test]
fn unknown_key_inside_org_is_rejected() {
    unknown_key_in_fixed_table("org");
}

#[test]
fn unknown_key_inside_jsx_is_rejected() {
    unknown_key_in_fixed_table("jsx");
}

#[test]
fn unknown_key_inside_tailwind_is_rejected() {
    unknown_key_in_fixed_table("tailwind");
}

#[test]
fn unknown_key_inside_tokens_is_rejected() {
    unknown_key_in_fixed_table("tokens");
}

#[test]
fn unparseable_palette_color_names_the_key() {
    let e = err(&swap("ink = \"#1a1a1a\"", "ink = \"not-a-color\""));
    assert!(detail(&e).contains("[palette].ink"), "{}", detail(&e));
    assert_eq!(
        e.location().map(|l| l.line),
        Some(line_of(
            &swap("ink = \"#1a1a1a\"", "ink = \"not-a-color\""),
            "not-a-color"
        ))
    );
}

#[test]
fn palette_value_must_be_a_string() {
    let e = err(&swap("ink = \"#1a1a1a\"", "ink = 5"));
    assert!(detail(&e).contains("color literal must be a string"));
}

#[test]
fn empty_palette_is_legal() {
    let text = "[palette]\n\n[project]\ncss_root = \"s\"\ntokens_file = \"t.css\"\nroot_font_size = 16\n\n[scales]\nspacing = [1]\nfont_sizes = [1]\n\n[typography]\nfamilies = [\"x\"]\nweights = [400]\n\n[org]\nbuckets = [\"b\"]\n";
    assert!(valid_spec(text).palette.is_empty());
}

#[test]
fn unsorted_scale_names_the_offender() {
    let e = err(&swap(
        "spacing = [0, 4, 8, 12, 16, 24, 32, 48, 64]",
        "spacing = [0, 8, 4]",
    ));
    assert!(detail(&e).contains("[scales].spacing"), "{}", detail(&e));
    assert!(detail(&e).contains("not strictly ascending"));
}

#[test]
fn empty_required_scale_is_rejected() {
    let e = err(&swap(
        "font_sizes = [12, 14, 16, 20, 24, 32, 48]",
        "font_sizes = []",
    ));
    assert!(detail(&e).contains("[scales].font_sizes"));
}

#[test]
fn sizes_and_radii_validate_only_when_declared() {
    let spec = valid_spec(&swap("radii = [0, 4, 8, 16]", "radii = []"));
    assert!(spec.scales.radii.is_empty() && spec.scales.sizes.is_empty());
    let e = err(&swap("radii = [0, 4, 8, 16]", "radii = [4, 4]"));
    assert!(detail(&e).contains("[scales].radii"));
    let e = err(&swap(
        "radii = [0, 4, 8, 16]",
        "radii = [0]\nsizes = [8, 4]",
    ));
    assert!(detail(&e).contains("[scales].sizes"));
}

#[test]
fn dangling_role_reference_is_invalid() {
    let e = err(&swap(
        "body = [\"ink\", \"paper\"]",
        "body = [\"ink\", \"ghost\"]",
    ));
    assert!(detail(&e).contains("[palette.roles].body"));
    assert!(detail(&e).contains("`ghost` is not a declared palette name"));
}

#[test]
fn role_pair_floor_defaults_and_extended_form() {
    let spec = valid_spec(full());
    assert!((spec.roles["body"].floor - catalog::CONTRAST_AA_FLOOR).abs() < f64::EPSILON);
    let spec = valid_spec(&swap(
        "body = [\"ink\", \"paper\"]",
        "body = { pair = [\"ink\", \"paper\"], floor = 3 }",
    ));
    assert!((spec.roles["body"].floor - 3.0).abs() < f64::EPSILON);
}

fn malformed_role_names_the_role(value: &str, needle: &str) {
    let e = err(&swap(
        "body = [\"ink\", \"paper\"]",
        &format!("body = {value}"),
    ));
    assert!(
        detail(&e).contains("[palette.roles") && detail(&e).contains("body"),
        "{value}: {}",
        detail(&e)
    );
    assert!(detail(&e).contains(needle), "{value}: {}", detail(&e));
}

#[test]
fn a_non_numeric_role_floor_names_the_role() {
    malformed_role_names_the_role(
        "{ pair = [\"ink\", \"paper\"], floor = \"x\" }",
        "floor must be a number",
    );
}

#[test]
fn a_zero_role_floor_names_the_role() {
    malformed_role_names_the_role(
        "{ pair = [\"ink\", \"paper\"], floor = 0 }",
        "floor must be > 0",
    );
}

#[test]
fn a_role_table_without_a_pair_names_the_role() {
    malformed_role_names_the_role("{ floor = 3 }", "table form needs `pair`");
}

#[test]
fn a_role_table_with_an_unknown_key_names_the_role() {
    malformed_role_names_the_role(
        "{ pair = [\"ink\", \"paper\"], flor = 3 }",
        "unknown key `flor`",
    );
}

#[test]
fn a_bare_string_role_names_the_role() {
    malformed_role_names_the_role("\"ink\"", "must be a [foreground, background] pair or");
}

#[test]
fn a_one_name_role_pair_names_the_role() {
    malformed_role_names_the_role("[\"ink\"]", "must be a [foreground, background] pair");
}

#[test]
fn a_role_pair_with_a_number_names_the_role() {
    malformed_role_names_the_role("[\"ink\", 1]", "names must be strings");
}

#[test]
fn a_misspelt_role_floor_key_suggests_floor() {
    let e = err(&swap(
        "body = [\"ink\", \"paper\"]",
        "body = { pair = [\"ink\", \"paper\"], flor = 3 }",
    ));
    assert_eq!(e.suggestion(), Some("floor"));
}

#[test]
fn roles_must_be_a_table() {
    let text = swap(
        "[palette.roles]\nbody = [\"ink\", \"paper\"]\ndanger = [\"danger\", \"paper\"]\nwarning = [\"warning\", \"paper\"]\nsuccess = [\"success\", \"paper\"]\n",
        "",
    );
    let text = swap_in(&text, "[palette]\n", "[palette]\nroles = 3\n");
    assert!(detail(&err(&text)).contains("[palette].roles"));
}

/// The default preset with `SPACE001 = "warn"` added to `[lint]`, then `from` replaced by `to`.
fn swap_sp(from: &str, to: &str) -> String {
    let text = full().replacen("[lint]\n", "[lint]\nSPACE001 = \"warn\"\n", 1);
    assert!(text.contains(from));
    text.replacen(from, to, 1)
}

fn swap_in(text: &str, from: &str, to: &str) -> String {
    assert!(text.contains(from));
    text.replacen(from, to, 1)
}

#[test]
fn layers_are_optional_ints() {
    let text = swap(
        "[layers]\nbase = 0\ndropdown = 100\noverlay = 200\ntoast = 300\n",
        "",
    );
    assert!(valid_spec(&text).layers.is_empty());
    let e = err(&swap("base = 0", "base = \"zero\""));
    assert_eq!(
        e.location().map(|l| l.line),
        Some(line_of(full(), "base = 0")),
        "{e}"
    );
}

// frob:tests crates/crunk-spec/src/model.rs::DesignSpec.severity
#[test]
fn lint_catalog_and_overrides() {
    let spec = valid_spec(&swap_sp("SPACE001 = \"warn\"", "SPACE001 = \"warn\""));
    assert_eq!(spec.severity("SPACE001"), Severity::Warn, "override");
    // frob:ticket 01M9PTHJKKE0H25QF8VY13BP97
    assert!(
        valid_spec(full()).lint.rules.is_empty(),
        "the shipped preset sets no [lint] severity (it used to ship SPACE001 = \"warn\")"
    );
    assert_eq!(
        spec.severity("COLOR001"),
        Severity::Error,
        "catalog default"
    );
    assert_eq!(
        spec.severity("TW003"),
        Severity::Warn,
        "catalog warn default"
    );
    assert_eq!(
        spec.severity("NOPE999"),
        Severity::Error,
        "unknown falls back to error"
    );
}

// frob:tests crates/crunk-spec/src/model.rs::DesignSpec.severity
#[test]
fn lint_catalog_and_overrides_part_2() {
    let spec = valid_spec(&swap_sp("SPACE001 = \"warn\"", "SPACE001 = \"off\""));
    assert_eq!(spec.severity("SPACE001"), Severity::Off);
}

#[test]
fn lint_errors_are_located() {
    let e = err(&swap_sp("SPACE001 = \"warn\"", "SPACE01 = \"warn\""));
    assert_eq!(e.key(), Some("SPACE01"));
    assert_eq!(e.suggestion(), Some("SPACE001"));
    assert!(detail(&e).contains("unknown rule id"));
    let e = err(&swap_sp("SPACE001 = \"warn\"", "SPACE001 = \"loud\""));
    assert!(detail(&e).contains("severity must be error/warn/off"));
    let e = err(&swap("fix_tolerance = 0.15", "fix_tolerance = 1.5"));
    assert!(detail(&e).contains("fix_tolerance"));
    let e = err(&swap("fix_tolerance = 0.15", "fix_tolerance = 0"));
    assert!(detail(&e).contains("fix_tolerance"));
    let e = err(&swap("color_tolerance = 8.0", "color_tolerance = 0"));
    assert!(detail(&e).contains("color_tolerance"));
}

#[test]
fn lint_absent_defaults() {
    let text = swap("[lint]\nfix_tolerance = 0.15\ncolor_tolerance = 8.0\n", "");
    let spec = valid_spec(&text);
    assert!(spec.lint.rules.is_empty());
    assert!((spec.lint.fix_tolerance - 0.15).abs() < f64::EPSILON);
    assert!((spec.lint.color_tolerance - 8.0).abs() < f64::EPSILON);
}

// frob:ticket 01M8MMBWYDB4VEVTWET7T6962H
// frob:tests crates/crunk-spec/src/catalog.rs::is_rule_id
// frob:tests crates/crunk-spec/src/catalog.rs::is_family
// frob:tests crates/crunk-spec/src/model.rs::DesignSpec.severity
#[test]
fn lint_accepts_any_rule_id_and_any_family_prefix() {
    let spec = valid_spec(&swap_sp(
        "SPACE001 = \"warn\"",
        "SPACE001 = \"warn\"\nGX002 = \"off\"\nGX = \"off\"\nCRAFT = \"warn\"\nTW = \"off\"",
    ));
    assert_eq!(spec.severity("GX002"), Severity::Off);
    assert_eq!(spec.severity("GX004"), Severity::Off, "the family entry");
    assert_eq!(spec.severity("CRAFT003"), Severity::Warn);
    assert_eq!(spec.severity("TW005"), Severity::Off, "a catalog family");
    assert_eq!(spec.severity("SPACE001"), Severity::Warn);
    assert!(spec.lint_names("GX005") && !spec.lint_names("UX001"));
    // An id that is no rule is still refused, with the nearest suggestion.
    let e = err(&swap_sp("SPACE001 = \"warn\"", "GX99 = \"off\""));
    assert!(detail(&e).contains("unknown rule id"), "{}", detail(&e));
    assert!(catalog::is_rule_id("GX002") && !catalog::is_rule_id("GX0002"));
    assert!(catalog::is_family("GX") && !catalog::is_family("ZZ"));
}

#[test]
fn org_values_and_defaults() {
    let spec = valid_spec(&swap("class_case = \"kebab\"", "class_case = \"camel\""));
    assert_eq!(spec.org.class_case, ClassCase::Camel);
    assert_eq!(spec.org.model, OrgModel::Buckets);
    assert!(spec.org.ignore.is_empty() && spec.org.entry.is_empty());
}

#[test]
fn org_values_and_defaults_part_2() {
    let e = err(&swap("class_case = \"kebab\"", "class_case = \"pascal\""));
    assert!(e.key().is_none());
    assert_eq!(
        e.location().map(|l| l.line),
        Some(line_of(full(), "class_case")),
        "{e}"
    );
}

#[test]
fn org_values_and_defaults_part_3() {
    let spec = valid_spec(&with("[org2]\n").replace("[org2]\n", ""));
    assert!(spec.org.component_prefix && spec.org.tokens_only_custom_props);
}

#[test]
fn org_values_and_defaults_part_4() {
    let spec = valid_spec(&swap(
        "class_case = \"kebab\"",
        "model = \"utility-first\"\nignore = [\"a\"]\nentry = [\"b\"]",
    ));
    assert_eq!(spec.org.model, OrgModel::UtilityFirst);
    assert_eq!(spec.org.ignore, ["a"]);
    assert_eq!(spec.org.entry, ["b"]);
    assert!(
        err(&swap("class_case = \"kebab\"", "model = \"flat\""))
            .location()
            .is_some()
    );
}

fn missing_required_section_names_it(section: &str) {
    let start = full().find(&format!("[{section}]")).unwrap();
    let rest = &full()[start + 1..];
    let end = rest.find("\n[").map_or(full().len(), |i| start + 1 + i + 1);
    let mut text = full().to_owned();
    text.replace_range(start..end, "");
    if section == "palette" {
        text = text.replace("[palette.roles]\nbody = [\"ink\", \"paper\"]\n", "");
    }
    let e = err(&text);
    assert!(
        detail(&e).contains(&format!("missing required section [{section}]")),
        "{section}: {}",
        detail(&e)
    );
}

#[test]
fn a_missing_project_section_is_named() {
    missing_required_section_names_it("project");
}

#[test]
fn a_missing_palette_section_is_named() {
    missing_required_section_names_it("palette");
}

#[test]
fn a_missing_scales_section_is_named() {
    missing_required_section_names_it("scales");
}

#[test]
fn a_missing_typography_section_is_named() {
    missing_required_section_names_it("typography");
}

#[test]
fn a_missing_org_section_is_named() {
    missing_required_section_names_it("org");
}

#[test]
fn section_of_the_wrong_shape_is_invalid() {
    let text = swap("[project]\n", "project = 3\n[projectx]\n");
    assert_eq!(err(&text).kind(), SpecErrorKind::Invalid);
}

#[test]
fn typography_validation() {
    let e = err(&swap("weights = [400, 500, 700]", "weights = []"));
    assert!(detail(&e).contains("[typography].weights"));
    let e = err(&swap(
        "families = [\"Inter\", \"system-ui\", \"sans-serif\"]",
        "families = []",
    ));
    assert!(detail(&e).contains("[typography].families"));
}

#[test]
fn stacks_default_empty_match_case_insensitively_and_reject_strangers() {
    assert!(valid_spec(full()).typography.stacks.is_empty());
    let spec = valid_spec(&with(
        "[typography.stacks]\nsans = [\"inter\", \"SYSTEM-UI\"]",
    ));
    assert_eq!(spec.typography.stacks["sans"], ["inter", "SYSTEM-UI"]);
    let e = err(&with("[typography.stacks]\nsans = [\"Comic\"]"));
    assert!(detail(&e).contains("[typography.stacks].sans"));
    assert!(detail(&e).contains("not in declared families"));
    let e = err(&with("[typography.stacks]\nsans = []"));
    assert!(detail(&e).contains("must not be empty"));
}

#[test]
fn tokens_defaults_and_prefix_rules() {
    let spec = valid_spec(full());
    assert_eq!(spec.tokens.color, "color");
    assert_eq!(spec.tokens.space, "space");
    assert_eq!(spec.tokens.font_size, "font-size");
    assert_eq!(spec.tokens.radius, "radius");
    assert_eq!(spec.tokens.layer, "layer");
    assert_eq!(spec.tokens.font_family, "font-family");
    assert_eq!(spec.tokens.size, "size");
    assert_eq!(spec.tokens.header, "");
    assert_eq!(spec.tokens.json_file, "");
}

#[test]
fn tokens_defaults_and_prefix_rules_part_2() {
    let e = err(&with("[tokens.prefixes]\ncolor = \"Bad_Prefix\""));
    assert!(detail(&e).contains("[tokens.prefixes].color"));
}

fn empty_token_prefix_is_refused(key: &str) {
    let e = err(&with(&format!("[tokens.prefixes]\n{key} = \"\"")));
    assert!(detail(&e).contains("prefix must not be empty"), "{key}");
}

#[test]
fn an_empty_space_token_prefix_is_refused() {
    empty_token_prefix_is_refused("space");
}

#[test]
fn an_empty_font_size_token_prefix_is_refused() {
    empty_token_prefix_is_refused("font_size");
}

#[test]
fn an_empty_radius_token_prefix_is_refused() {
    empty_token_prefix_is_refused("radius");
}

#[test]
fn an_empty_size_token_prefix_is_refused() {
    empty_token_prefix_is_refused("size");
}

#[test]
fn tokens_defaults_and_prefix_rules_part_3() {
    let spec = valid_spec(&with(
        "[tokens.prefixes]\ncolor = \"\"\nlayer = \"\"\nfont_family = \"\"",
    ));
    assert_eq!(naming::color_token(&spec.tokens, "ink"), "--ink");
}

#[test]
fn tokens_defaults_and_prefix_rules_part_4() {
    let e = err(&with("[tokens]\nbogus = 1"));
    assert_eq!(e.key(), Some("bogus"));
}

#[test]
fn tokens_defaults_and_prefix_rules_part_5() {
    let e = err(&with("[tokens]\nprefixes = { colour = \"c\" }"));
    assert_eq!(e.suggestion(), Some("color"));
}

#[test]
fn tokens_header_and_json_file() {
    let spec = valid_spec(&with(
        "[tokens]\nheader = \"/* keep */\"\njson_file = \"tokens.json\"",
    ));
    assert_eq!(spec.tokens.header, "/* keep */");
    assert_eq!(spec.tokens.json_file, "tokens.json");
}

fn bad_tokens_header_is_refused(header: &str, needle: &str) {
    let e = err(&with(&format!("[tokens]\nheader = \"{header}\"")));
    assert!(detail(&e).contains(needle), "{header}: {}", detail(&e));
}

#[test]
fn a_tokens_header_without_an_opener_is_refused() {
    bad_tokens_header_is_refused("bare", "must start with '/*'");
}

#[test]
fn a_tokens_header_without_a_closer_is_refused() {
    bad_tokens_header_is_refused("/* open", "must end with '*/'");
}

#[test]
fn a_tokens_header_with_an_interior_closer_is_refused() {
    bad_tokens_header_is_refused("/* a */ b */", "interior '*/'");
}

#[test]
fn jsx_and_tailwind_defaults_and_values() {
    let spec = valid_spec(full());
    assert!(spec.jsx.globs.is_empty());
    assert_eq!(spec.tailwind.config, "");
    assert_eq!(spec.tailwind.tokens_file, "");
    assert!(!spec.tailwind.namespace_keys && !spec.tailwind.alpha_channels);
    assert_eq!(spec.tailwind.version, TailwindVersion::Auto);
}

#[test]
fn jsx_and_tailwind_defaults_and_values_part_2() {
    let spec = valid_spec(&with(
        "[jsx]\nglobs = [\"src/**/*.tsx\"]\n[tailwind]\nconfig = \"tw.config.ts\"\ntokens_file = \"tw.json\"\nnamespace_keys = true\nalpha_channels = true\nversion = \"v4\"\ncss_entry = \"a.css\"",
    ));
    assert_eq!(spec.jsx.globs, ["src/**/*.tsx"]);
    assert!(spec.tailwind.namespace_keys && spec.tailwind.alpha_channels);
    assert_eq!(spec.tailwind.version, TailwindVersion::V4);
    assert_eq!(spec.tailwind.css_entry, "a.css");
    assert!(load(&with("[tailwind]\nversion = \"v9\"")).is_err());
}

// frob:tests crates/crunk-spec/src/model.rs::tokens_path
#[test]
fn path_base_law_project_file_keys_resolve_against_css_root_others_against_root() {
    let spec = valid_spec(&with(
        "[tailwind]\nconfig = \"tw/tailwind.config.ts\"\ntokens_file = \"tailwind.tokens.json\"\n[tokens]\njson_file = \"out/tokens.json\"",
    ));
    // [project] tokens_file: against css_root.
    assert_eq!(spec.tokens_path(), PathBuf::from("/proj/styles/tokens.css"));
    // Every other *_file key: against the project root, never css_root.
    assert_eq!(
        spec.tailwind_tokens_path(),
        Some(PathBuf::from("/proj/tailwind.tokens.json"))
    );
    assert_eq!(
        spec.json_tokens_path(),
        Some(PathBuf::from("/proj/out/tokens.json"))
    );
    assert_eq!(
        spec.tailwind_config_path(),
        Some(PathBuf::from("/proj/tw/tailwind.config.ts"))
    );
}

// frob:tests crates/crunk-spec/src/model.rs::tokens_path
#[test]
fn path_base_law_project_file_keys_resolve_against_css_root_others_against_root_part_2() {
    // Unset keys have no path.
    let bare = valid_spec(full());
    assert_eq!(bare.tailwind_tokens_path(), None);
    assert_eq!(bare.json_tokens_path(), None);
    assert_eq!(bare.tailwind_config_path(), None);
}

#[test]
fn paths_collapse_dot_segments_lexically() {
    let spec = valid_spec(&swap(
        "css_root = \"styles\"",
        "css_root = \"./a/../styles\"",
    ));
    assert_eq!(spec.css_root(), PathBuf::from("/proj/styles"));
}

#[test]
fn paths_collapse_dot_segments_lexically_part_2() {
    let spec = valid_spec(&swap(
        "tokens_file = \"tokens.css\"",
        "tokens_file = \"../up.css\"",
    ));
    assert_eq!(spec.tokens_path(), PathBuf::from("/proj/up.css"));
}

#[test]
fn preset_comments_state_the_path_base_rule() {
    for (name, text) in crunk_spec::presets::PRESETS {
        assert!(text.contains("resolves against css_root"), "{name}");
        assert!(text.contains("project root"), "{name}");
        assert!(
            valid_spec(text).palette.contains_key("ink"),
            "{name} must load"
        );
    }
    assert_eq!(crunk_spec::presets::preset_names(), ["default", "mono"]);
    assert!(crunk_spec::presets::preset("nope").is_none());
}

// frob:ticket 01M5K5SWHDE7FP0FPDHQWH2ZRH
// frob:tests crates/crunk-spec/src/presets.rs::DEFAULT
#[test]
fn default_preset_declares_the_state_roles() {
    let spec = valid_spec(crunk_spec::presets::DEFAULT);
    let names: Vec<&str> = spec.roles.keys().map(String::as_str).collect();
    assert_eq!(names, ["body", "danger", "warning", "success"]);
    for role in ["danger", "warning", "success"] {
        assert_eq!(spec.roles[role].background, "paper", "{role}");
        assert!(spec.palette.contains_key(role), "{role} has its own colour");
    }
}

// frob:ticket 01M5K5SWHDE7FP0FPDHQWH2ZRH
// frob:tests crates/crunk-spec/src/presets.rs::MONO
#[test]
fn mono_preset_declares_the_state_roles_too() {
    let spec = valid_spec(crunk_spec::presets::MONO);
    for role in ["danger", "warning", "success"] {
        assert!(spec.roles.contains_key(role), "{role}");
    }
}

#[test]
fn breakpoints_precedence() {
    // Absent, no tailwind: BP off.
    let spec = valid_spec(full());
    assert!(spec.breakpoints.points.is_empty() && spec.breakpoints.base_required.is_empty());
}

#[test]
fn breakpoints_precedence_part_2() {
    // Absent, tailwind declared: v3 defaults.
    let spec = valid_spec(&with("[tailwind]\nconfig = \"tailwind.config.ts\""));
    assert_eq!(
        spec.breakpoints
            .points
            .iter()
            .map(|(k, v)| (k.as_str(), *v))
            .collect::<Vec<_>>(),
        [
            ("sm", 640),
            ("md", 768),
            ("lg", 1024),
            ("xl", 1280),
            ("2xl", 1536)
        ]
    );
    assert_eq!(
        spec.breakpoints.base_required,
        catalog::DEFAULT_BASE_REQUIRED
    );
}

#[test]
fn breakpoints_precedence_part_3() {
    // Declared wins, keeping base_required split off.
    let spec = valid_spec(&with(
        "[tailwind]\nconfig = \"tailwind.config.ts\"\n[breakpoints]\nsm = 600\nmd = 900\nbase_required = [\"flex\", \"w-\"]",
    ));
    assert_eq!(spec.breakpoints.points.len(), 2);
    assert_eq!(spec.breakpoints.points["sm"], 600);
    assert_eq!(spec.breakpoints.base_required, ["flex", "w-"]);
}

#[test]
fn breakpoints_precedence_part_4() {
    // Declared without base_required: documented default list.
    let spec = valid_spec(&with("[breakpoints]\nsm = 600"));
    assert_eq!(
        spec.breakpoints.base_required,
        catalog::DEFAULT_BASE_REQUIRED
    );
    // Bad values.
    assert!(detail(&err(&with("[breakpoints]\nsm = \"wide\""))).contains("integer px"));
    assert!(detail(&err(&with("[breakpoints]\nsm = 6.5"))).contains("integer px"));
    assert!(detail(&err(&with("[breakpoints]\nbase_required = [1]"))).contains("list of strings"));
}

// frob:tests crates/crunk-spec/src/catalog.rs::Severity.as_str
// frob:tests crates/crunk-spec/src/catalog.rs::Severity.parse
#[test]
fn catalog_rows() {
    let ids = catalog::rule_ids();
    assert_eq!(ids.len(), 41);
    assert!(ids.contains(&"SIZE001".to_owned()));
    assert_eq!(catalog::default_severity("SIZE001"), Some(Severity::Warn));
    for id in ["BP001", "BP002", "BP003"] {
        assert_eq!(catalog::default_severity(id), Some(Severity::Error));
    }
    assert_eq!(
        catalog::default_severity("GALLERY005"),
        Some(Severity::Warn)
    );
    assert!(catalog::is_rule_id("TW005") && !catalog::is_rule_id("TW006"));
    assert_eq!(Severity::parse("warn"), Some(Severity::Warn));
    assert_eq!(Severity::Off.to_string(), "off");
}

fn gallery(extra: &str) -> String {
    with(&format!(
        "[[platform]]\nid = \"desk\"\nrenderer = \"web\"\nengine = \"chromium\"\nviewport = {{ width = 1280, height = 800 }}\ntags = [\"d\"]\n\n[[platform]]\nid = \"mob\"\nrenderer = \"web\"\nengine = \"webkit\"\nviewport = {{ width = 390, height = 844 }}\ntags = [\"m\"]\n\n{extra}"
    ))
}

#[test]
fn screens_and_platforms_absent_default_empty() {
    let spec: DesignSpec = valid_spec(full());
    assert!(spec.platforms.is_empty() && spec.screens.is_empty());
    assert!(spec.sessions.is_empty() && spec.mock_sets.is_empty());
}

#[test]
fn web_and_command_platforms_resolve_defaults() {
    let spec = valid_spec(&gallery(
        "[[platform]]\nid = \"cmd\"\nrenderer = \"command\"\ncommand = \"run\"\n",
    ));
    let json = serde_json::to_value(&spec.platforms).unwrap();
    assert_eq!(json["desk"]["params"]["device_scale"], 1.0);
    assert_eq!(json["desk"]["params"]["settle_ms"], 500);
    assert_eq!(json["desk"]["params"]["java_script_enabled"], true);
    assert_eq!(
        json["desk"]["params"]["media"]["color_scheme"],
        "no-preference"
    );
    assert_eq!(
        json["desk"]["params"]["cpu_throttle"],
        serde_json::Value::Null
    );
    assert_eq!(json["cmd"]["params"]["command"], "run");
    assert_eq!(json["cmd"]["params"]["env"], serde_json::json!({}));
    assert_eq!(
        spec.platforms.keys().collect::<Vec<_>>(),
        ["desk", "mob", "cmd"]
    );
}

#[test]
fn platform_errors_are_named_and_located() {
    let e = err(&with("[[platform]]\nid = \"a\"\nrenderer = \"wbe\"\n"));
    assert!(
        detail(&e).contains("unknown renderer id `wbe`"),
        "{}",
        detail(&e)
    );
    assert_eq!(e.suggestion(), Some("web"));
    assert!(e.location().is_some());
}

#[test]
fn platform_errors_are_named_and_located_part_2() {
    let dup = "[[platform]]\nid = \"a\"\nrenderer = \"command\"\ncommand = \"x\"\n";
    let e = err(&with(&format!("{dup}\n{dup}")));
    assert!(detail(&e).contains("duplicate platform id `a`"));
}

#[test]
fn platform_errors_are_named_and_located_part_3() {
    let e = err(&with(
        "[[platform]]\nid = \"a\"\nrenderer = \"web\"\nviewport = { width = 1, height = 1 }\n",
    ));
    assert!(detail(&e).contains("requires `engine`"));
}

#[test]
fn platform_errors_are_named_and_located_part_4() {
    let e = err(&with(
        "[[platform]]\nid = \"a\"\nrenderer = \"web\"\nengine = \"opera\"\nviewport = { width = 1, height = 1 }\n",
    ));
    assert!(e.location().is_some(), "{e}");
}

#[test]
fn platform_errors_are_named_and_located_part_5() {
    let e = err(&with(
        "[[platform]]\nid = \"a\"\nrenderer = \"web\"\nengine = \"webkit\"\ncommand = \"x\"\nviewport = { width = 1, height = 1 }\n",
    ));
    assert!(detail(&e).contains("`command` is not a key of the `web` renderer"));
}

#[test]
fn platform_errors_are_named_and_located_part_6() {
    let e = err(&with(
        "[[platform]]\nid = \"a\"\nrenderer = \"command\"\nengine = \"webkit\"\ncommand = \"x\"\n",
    ));
    assert!(detail(&e).contains("`engine` is not a key of the `command` renderer"));
}

#[test]
fn platform_errors_are_named_and_located_part_7() {
    let e = err(&with(
        "[[platform]]\nid = \"a\"\nrenderer = \"command\"\ncommand = \"\"\n",
    ));
    assert!(detail(&e).contains("command must not be empty"));
}

#[test]
fn platform_errors_are_named_and_located_part_8() {
    let e = err(&with("[[platform]]\nid = \"a\"\nrenderer = \"command\"\n"));
    assert!(detail(&e).contains("requires `command`"));
}

#[test]
fn platform_errors_are_named_and_located_part_9() {
    let e = err(&with(
        "[[platform]]\nid = \"a\"\nrenderer = \"command\"\ncommand = \"x\"\nbogus = 1\n",
    ));
    assert_eq!(e.key(), Some("bogus"));
}

fn bad_numeric_platform_param_is_refused(extra: &str, needle: &str) {
    let e = err(&with(&format!(
        "[[platform]]\nid = \"a\"\nrenderer = \"web\"\nengine = \"chromium\"\nviewport = {{ width = 10, height = 10 }}\n{extra}\n"
    )));
    assert!(detail(&e).contains(needle), "{extra}: {}", detail(&e));
}

#[test]
fn a_zero_device_scale_is_refused() {
    bad_numeric_platform_param_is_refused("device_scale = 0", "device_scale");
}

#[test]
fn a_sub_one_cpu_throttle_is_refused() {
    bad_numeric_platform_param_is_refused("cpu_throttle = 0.5", "cpu_throttle");
}

#[test]
fn a_zero_network_download_is_refused() {
    bad_numeric_platform_param_is_refused(
        "network_throttle = { download = 0, upload = 1 }",
        "download and upload",
    );
}

#[test]
fn a_negative_network_latency_is_refused() {
    bad_numeric_platform_param_is_refused(
        "network_throttle = { download = 1, upload = 1, latency = -1 }",
        "latency",
    );
}

#[test]
fn a_zero_viewport_width_is_refused() {
    assert!(detail(&err(&with("[[platform]]\nid = \"a\"\nrenderer = \"web\"\nengine = \"chromium\"\nviewport = { width = 0, height = 10 }\n"))).contains("viewport"));
}

#[test]
fn screens_resolve_tags_and_report_dangling_references() {
    let ok_screen = "[[screen]]\nid = \"home\"\nentry = \"/\"\napplies_to = [\"tag:d\", \"mob\"]\n[[screen.states]]\nid = \"a\"\n[[screen.states]]\nid = \"b\"\napplies_to = [\"tag:m\"]\ndiff_against = \"a\"\n";
    let spec = valid_spec(&gallery(ok_screen));
    assert_eq!(spec.screens["home"].states.len(), 2);
}

fn bad_screen_body_is_refused(body: &str, needle: &str) {
    let e = err(&gallery(&format!(
        "[[screen]]\nid = \"home\"\nentry = \"/\"\n{body}"
    )));
    assert!(detail(&e).contains(needle), "{needle}: {}", detail(&e));
    assert!(e.location().is_some(), "{needle} is located");
}

#[test]
fn an_undeclared_applies_to_platform_is_refused() {
    bad_screen_body_is_refused(
        "applies_to = [\"ghost\"]\n[[screen.states]]\nid = \"a\"\n",
        "undeclared platform id `ghost`",
    );
}

#[test]
fn an_unknown_applies_to_tag_is_refused() {
    bad_screen_body_is_refused(
        "applies_to = [\"tag:zz\"]\n[[screen.states]]\nid = \"a\"\n",
        "unknown tag `tag:zz`",
    );
}

#[test]
fn a_state_platform_outside_the_screen_set_is_refused() {
    bad_screen_body_is_refused(
        "applies_to = [\"desk\"]\n[[screen.states]]\nid = \"a\"\napplies_to = [\"mob\"]\n",
        "not a subset of the screen's",
    );
}

#[test]
fn a_dangling_session_id_is_refused() {
    bad_screen_body_is_refused(
        "[[screen.states]]\nid = \"a\"\nsession = \"s\"\n",
        "dangling session id `s`",
    );
}

#[test]
fn a_dangling_mock_id_is_refused() {
    bad_screen_body_is_refused(
        "[[screen.states]]\nid = \"a\"\nmock = \"m\"\n",
        "dangling mock id `m`",
    );
}

#[test]
fn a_dangling_diff_against_id_is_refused() {
    bad_screen_body_is_refused(
        "[[screen.states]]\nid = \"a\"\ndiff_against = \"z\"\n",
        "dangling sibling state id `z`",
    );
}

#[test]
fn an_empty_action_selector_is_refused() {
    bad_screen_body_is_refused(
        "[[screen.states]]\nid = \"a\"\nactions = [{ kind = \"click\", selector = \"\" }]\n",
        "selector must not be empty",
    );
}

#[test]
fn an_out_of_range_network_status_is_refused() {
    bad_screen_body_is_refused(
        "[[screen.states]]\nid = \"a\"\nnetwork = [{ url_pattern = \"u\", action = \"status\", status = 99 }]\n",
        "valid HTTP status",
    );
}

#[test]
fn a_zero_network_delay_is_refused() {
    bad_screen_body_is_refused(
        "[[screen.states]]\nid = \"a\"\nnetwork = [{ url_pattern = \"u\", action = \"delay\", delay_ms = 0 }]\n",
        "delay_ms must be greater than 0",
    );
}

#[test]
fn a_zero_wait_for_timeout_is_refused() {
    bad_screen_body_is_refused(
        "[[screen.states]]\nid = \"a\"\nactions = [{ kind = \"wait_for\", selector = \"x\", timeout_ms = 0 }]\n",
        "timeout_ms must be greater than 0",
    );
}

#[test]
fn screens_resolve_tags_and_report_dangling_references_part_3() {
    let e = err(&gallery(
        "[[screen]]\nid = \"home\"\nentry = \"/\"\nstates = []\n",
    ));
    assert!(detail(&e).contains("at least one state"));
}

#[test]
fn screens_resolve_tags_and_report_dangling_references_part_4() {
    let e = err(&gallery(
        "[[screen]]\nid = \"home\"\nentry = \"/\"\n[[screen.states]]\nid = \"a\"\nactions = [{ kind = \"dance\", selector = \"x\" }]\n",
    ));
    assert_eq!(e.kind(), SpecErrorKind::Invalid);
}

fn hostile_screen_id_is_refused(bad: &str) {
    let e = err(&gallery(&format!(
        "[[screen]]\nid = \"{bad}\"\nentry = \"/\"\n[[screen.states]]\nid = \"a\"\n"
    )));
    assert!(
        detail(&e).contains("screen id must match"),
        "{bad}: {}",
        detail(&e)
    );
}

// frob:ticket 01M8MRHCHWA5AYS2FV1SNPHJNN
// frob:tests crates/crunk-spec/src/validate.rs::valid_id
#[test]
fn a_screen_id_that_climbs_out_is_refused() {
    hostile_screen_id_is_refused("../evil");
}

// frob:ticket 01M8MRHCHWA5AYS2FV1SNPHJNN
// frob:tests crates/crunk-spec/src/validate.rs::valid_id
#[test]
fn a_screen_id_with_a_slash_is_refused() {
    hostile_screen_id_is_refused("a/b");
}

// frob:ticket 01M8MRHCHWA5AYS2FV1SNPHJNN
// frob:tests crates/crunk-spec/src/validate.rs::valid_id
#[test]
fn a_screen_id_with_a_backslash_is_refused() {
    hostile_screen_id_is_refused("a\\\\b");
}

// frob:ticket 01M8MRHCHWA5AYS2FV1SNPHJNN
// frob:tests crates/crunk-spec/src/validate.rs::valid_id
#[test]
fn a_screen_id_of_two_dots_is_refused() {
    hostile_screen_id_is_refused("..");
}

// frob:ticket 01M8MRHCHWA5AYS2FV1SNPHJNN
// frob:tests crates/crunk-spec/src/validate.rs::valid_id
#[test]
fn a_screen_id_with_a_dot_run_is_refused() {
    hostile_screen_id_is_refused("a..b");
}

// frob:ticket 01M8MRHCHWA5AYS2FV1SNPHJNN
// frob:tests crates/crunk-spec/src/validate.rs::valid_id
#[test]
fn a_capitalised_screen_id_is_refused() {
    hostile_screen_id_is_refused("Home");
}

// frob:ticket 01M8MRHCHWA5AYS2FV1SNPHJNN
// frob:tests crates/crunk-spec/src/validate.rs::valid_id
#[test]
fn a_screen_id_starting_with_a_dash_is_refused() {
    hostile_screen_id_is_refused("-x");
}

// frob:ticket 01M8MRHCHWA5AYS2FV1SNPHJNN
// frob:tests crates/crunk-spec/src/validate.rs::valid_id
#[test]
fn a_screen_id_starting_with_a_dot_is_refused() {
    hostile_screen_id_is_refused(".x");
}

// frob:ticket 01M8MRHCHWA5AYS2FV1SNPHJNN
// frob:tests crates/crunk-spec/src/validate.rs::valid_id
#[test]
fn an_empty_screen_id_is_refused() {
    hostile_screen_id_is_refused("");
}

// frob:ticket 01M8MRHCHWA5AYS2FV1SNPHJNN
// frob:tests crates/crunk-spec/src/validate.rs::valid_id
#[test]
fn a_state_id_that_climbs_out_is_refused() {
    let e = err(&gallery(
        "[[screen]]\nid = \"home\"\nentry = \"/\"\n[[screen.states]]\nid = \"../x\"\n",
    ));
    assert!(detail(&e).contains("state id must match"), "{}", detail(&e));
}

#[test]
fn screens_resolve_tags_and_report_dangling_references_part_5() {
    let dup = "[[screen]]\nid = \"home\"\nentry = \"/\"\n[[screen.states]]\nid = \"a\"\n";
    let e = err(&gallery(&format!("{dup}\n{dup}")));
    assert!(detail(&e).contains("duplicate screen id `home`"));
}

#[test]
fn rosters_and_duplicate_ids() {
    let spec = valid_spec(&gallery(
        "[[session]]\nid = \"s\"\ndata = { role = \"admin\" }\n[[mock_set]]\nid = \"m\"\n[[screen]]\nid = \"h\"\nentry = \"/\"\n[[screen.states]]\nid = \"a\"\nsession = \"s\"\nmock = \"m\"\n",
    ));
    assert_eq!(
        spec.sessions["s"].data["role"],
        crunk_spec::Dyn::Str("admin".into())
    );
    let dup = "[[session]]\nid = \"s\"\n";
    let e = err(&with(&format!("{dup}{dup}")));
    assert!(detail(&e).contains("duplicate session id `s`"));
    let dup = "[[mock_set]]\nid = \"s\"\n";
    assert!(detail(&err(&with(&format!("{dup}{dup}")))).contains("duplicate mock_set id"));
}

// frob:ticket 01M91GG3S7Z4NSYTJT56KAK7QX
// frob:tests crates/crunk-spec/src/validate.rs::rosters
#[test]
fn a_session_id_that_climbs_out_of_a_directory_is_refused() {
    let e = err(&with(
        "[[session]]
id = \"../../evil\"
",
    ));
    assert!(
        detail(&e).contains("session id must match"),
        "{}",
        detail(&e)
    );
}

// frob:ticket 01M91GG3S7Z4NSYTJT56KAK7QX
// frob:tests crates/crunk-spec/src/validate.rs::rosters
#[test]
fn a_mock_set_id_with_a_separator_is_refused() {
    let e = err(&with(
        "[[mock_set]]
id = \"a/b\"
",
    ));
    assert!(
        detail(&e).contains("mock_set id must match"),
        "{}",
        detail(&e)
    );
}

#[test]
fn actions_round_trip_with_their_kind() {
    let spec = valid_spec(&gallery(
        "[[screen]]\nid = \"h\"\nentry = \"/\"\n[[screen.states]]\nid = \"a\"\nactions = [{ kind = \"fill\", selector = \"i\", value = \"v\" }, { kind = \"wait_for\", selector = \"d\" }]\n",
    ));
    let actions = &spec.screens["h"].states[0].actions;
    assert_eq!(
        actions[0],
        Action::Fill {
            selector: "i".into(),
            value: "v".into()
        }
    );
    assert_eq!(
        actions[1],
        Action::WaitFor {
            selector: "d".into(),
            timeout_ms: None
        }
    );
    let json = serde_json::to_value(actions).unwrap();
    assert_eq!(json[1]["kind"], "wait_for");
}

#[test]
fn tables_owned_by_other_crates_are_left_to_their_owners() {
    /// A stand-in for gob-check's table, registered in this test binary's inventory.
    #[derive(Debug, gob_config::ConfigTable)]
    #[config(table = "check")]
    #[allow(dead_code, reason = "registered for its name only")]
    struct Check {
        #[config(default = 1)]
        level: u32,
    }
    let spec = valid_spec(&with("[check]\nlevel = 2\n"));
    assert_eq!(spec.project.css_root, "styles");
}

#[test]
fn tables_owned_by_other_crates_are_left_to_their_owners_part_2() {
    let e = err(&with("[chekc]\nlevel = 2\n"));
    assert_eq!(e.key(), Some("chekc"));
    assert_eq!(e.suggestion(), Some("check"));
}

#[test]
fn error_display_names_file_line_and_column() {
    let e = err(&swap("css_root = \"styles\"", "css_rot = \"styles\""));
    let text = e.to_string();
    assert!(
        text.starts_with("crunk.toml:2:1: [project]: unknown key `css_rot`"),
        "{text}"
    );
    assert!(text.ends_with("did you mean `css_root`?"), "{text}");
    assert_eq!(
        SpecError::Invalid {
            path: "x".into(),
            at: None,
            detail: "d".into(),
            key: None,
            suggestion: None,
            also: Vec::new()
        }
        .to_string(),
        "x: d"
    );
}

// frob:ticket 01M9MHQ50SPN9PB6HP9YW8C588
// frob:tests crates/crunk-spec/src/load.rs::parse_spec
#[test]
fn every_unknown_key_of_the_file_is_reported_in_one_run() {
    let text =
        swap("[project]", "[project]\nextra_one = 1").replacen("[org]", "[org]\nmystery = 1", 1);
    let shown = err(&text).to_string();
    assert!(shown.contains("unknown key `extra_one`"), "{shown}");
    let line = line_of(&text, "mystery");
    assert!(
        shown.contains(&format!("; also: {line}:1: [org]: unknown key `mystery`")),
        "{shown}"
    );
}

// frob:ticket 01M9MHQ50SPN9PB6HP9YW8C588
// frob:tests crates/crunk-spec/src/load.rs::parse_spec
#[test]
fn every_missing_required_section_is_reported_in_one_run() {
    let shown = err("[project]\ncss_root = \"styles\"\n").to_string();
    assert!(
        shown.contains("missing required section [palette]"),
        "{shown}"
    );
    for section in ["scales", "typography", "org"] {
        assert!(shown.contains(&format!("[{section}]")), "{shown}");
    }
}

// frob:ticket 01M4CXSM408E7A05DWKENDB7V4
// frob:tests crates/crunk-spec/src/table.rs::ReviewConfig
#[test]
fn review_table_and_screen_review_fields_load_and_validate() {
    use crunk_spec::table::{Provenance, ReviewRequirement};
    let text = gallery(
        "[review]\nrequire_signed = true\n[[review.reviewers]]\nid = \"me@example.com\"\nkeys = [\"ABCD\"]\n\n[[screen]]\nid = \"home\"\nentry = \"/\"\nprovenance = \"agent\"\nreview = \"human\"\nsources = [\"src/home\"]\n[[screen.states]]\nid = \"a\"\n",
    );
    let spec = valid_spec(&text);
    assert!(spec.review.require_signed);
    assert_eq!(spec.review.reviewers[0].keys, ["ABCD"]);
    let home = &spec.screens["home"];
    assert_eq!(home.provenance, Some(Provenance::Agent));
    assert_eq!(home.review, Some(ReviewRequirement::Human));
    assert_eq!(home.sources.as_deref(), Some(&["src/home".to_owned()][..]));
    let dup = "[[review.reviewers]]\nid = \"a\"\n[[review.reviewers]]\nid = \"a\"\n";
    assert!(detail(&err(&with(dup))).contains("duplicate reviewer id `a`"));
    assert!(detail(&err(&with("[[review.reviewers]]\nid = \"\"\n"))).contains("id must not"));
    assert!(valid_spec(full()).review.is_default());
}

// frob:ticket 01M4CXT4Z45GR5QE71B10FRR8N
// frob:tests crates/crunk-spec/src/validate.rs::decisions
#[test]
fn decisions_table_declares_known_decisions_with_reasons() {
    let spec = valid_spec(&with("[decisions]\nfonts = \"Inter is the brand face\"\n"));
    assert!(spec.decided("fonts"));
    assert!(!spec.decided("accent"));
    assert!(valid_spec(full()).decisions.is_empty());
    let unknown = err(&with("[decisions]\nvibes = \"x\"\n"));
    assert!(detail(&unknown).contains("unknown decision `vibes`"));
    let blank = err(&with("[decisions]\nfonts = \"\"\n"));
    assert!(detail(&blank).contains("reason must not"));
}

// frob:ticket 01M5XCVZFESE41V1GVEYC5VP5X
// frob:tests crates/crunk-spec/src/table.rs::FigmaConfig
#[test]
fn figma_table_is_absent_by_default() {
    assert!(valid_spec(full()).figma.is_none());
}

// frob:ticket 01M5XCVZFESE41V1GVEYC5VP5X
// frob:tests crates/crunk-spec/src/table.rs::FigmaConfig
#[test]
fn figma_plan_sets_the_modes_limit() {
    let spec = valid_spec(&with("[figma]\nplan = \"professional\"\n"));
    assert_eq!(spec.figma.expect("figma").modes_limit(), Some(10));
}

// frob:ticket 01M5XCVZFESE41V1GVEYC5VP5X
// frob:tests crates/crunk-spec/src/table.rs::FigmaConfig
#[test]
fn figma_max_modes_overrides_the_plan() {
    let custom = valid_spec(&with("[figma]\nmax_modes = 4\n"))
        .figma
        .expect("figma");
    assert_eq!(custom.modes_limit(), Some(4));
}

// frob:ticket 01M5XCVZFESE41V1GVEYC5VP5X
// frob:tests crates/crunk-spec/src/table.rs::FigmaConfig
#[test]
fn figma_table_rejects_unknown_plans_and_zero_limits() {
    let unknown = err(&with("[figma]\nplan = \"bogus\"\n"));
    assert!(detail(&unknown).contains("bogus"));
    let zero = err(&with("[figma]\nmax_modes = 0\n"));
    assert!(detail(&zero).contains("max_modes"));
}

// frob:ticket 01M4D95WWXAWJF1M9ST8RX5YZG
// frob:tests crates/crunk-spec/src/table.rs::GameConfig
#[test]
fn game_table_loads_reports_missing_keys_and_rejects_unknown_or_duplicate_keys() {
    assert!(valid_spec(full()).game.is_none());
    let spec = valid_spec(&with(
        "[game]\ncoverage = [\"volume_channels\", \"glyph_icons\"]\n",
    ));
    let missing: Vec<&str> = spec
        .game
        .expect("game")
        .missing()
        .iter()
        .map(|m| m.0)
        .collect();
    assert_eq!(
        missing,
        [
            "haptics_toggle",
            "time_limits",
            "subtitle_format",
            "text_in_images"
        ]
    );
    let unknown = err(&with("[game]\ncoverage = [\"bogus\"]\n"));
    assert!(detail(&unknown).contains("unknown coverage key `bogus`"));
    let dup = err(&with(
        "[game]\ncoverage = [\"glyph_icons\", \"glyph_icons\"]\n",
    ));
    assert!(detail(&dup).contains("duplicate coverage key"));
}

// frob:ticket 01M4CXSEFJEZDQFGESPKDEW049
// frob:tests crates/crunk-spec/src/table.rs::GameConfig
// frob:tests crates/crunk-spec/src/table.rs::GameProfile
// frob:tests crates/crunk-spec/src/table.rs::GameAction
// frob:tests crates/crunk-spec/src/table.rs::GameSubtitles
#[test]
fn game_profiles_actions_and_subtitles_load_and_validate() {
    let spec = valid_spec(&with(concat!(
        "[game]\ndevices = [\"xbox\"]\nglyph_height_pct = 70\n",
        "[[game.profile]]\nid = \"tv\"\nkind = \"console\"\nwidth = 1920\nheight = 1080\n",
        "[[game.action]]\nid = \"jump\"\nremappable = true\nglyphs = [\"xbox\"]\n",
        "[game.subtitles]\nsize_px = 30\n",
    )));
    let game = spec.game.expect("game");
    assert_eq!(game.profiles[0].kind, "console");
    assert_eq!(game.actions[0].remappable, Some(true));
    assert_eq!(game.subtitles.expect("subtitles").size_px, Some(30));
    let kind = err(&with(
        "[game]\n[[game.profile]]\nid = \"a\"\nkind = \"toaster\"\nwidth = 1\nheight = 1\n",
    ));
    assert!(detail(&kind).contains("unknown profile kind `toaster`"));
    let dup = err(&with(
        "[game]\n[[game.action]]\nid = \"a\"\n[[game.action]]\nid = \"a\"\n",
    ));
    assert!(detail(&dup).contains("duplicate action id"));
    let glyph = err(&with("[game]\nglyph_height_pct = 0\n"));
    assert!(detail(&glyph).contains("glyph_height_pct"));
}

// frob:ticket 01M50AQ6XHV6Z8GS0V8J66M9GD
// frob:tests crates/crunk-spec/src/table.rs::PacksConfig
// frob:tests crates/crunk-spec/src/table.rs::PacksConfig.is_default
#[test]
fn packs_table_defaults_off_and_switches_crunk_web() {
    use crunk_spec::table::PacksConfig;
    assert!(!valid_spec(full()).packs.crunk_web, "packs are opt-in");
    assert!(PacksConfig::default().is_default());
    assert!(
        !PacksConfig {
            crunk_web: true,
            design_cycle: false
        }
        .is_default()
    );
    let on = valid_spec(&with("[packs]\ncrunk_web = true\n"));
    assert!(on.packs.crunk_web && !on.packs.design_cycle);
    let dc = valid_spec(&with("[packs]\ndesign_cycle = true\n"));
    assert!(dc.packs.design_cycle && !dc.packs.crunk_web);
    let bad = err(&with("[packs]\nunknown = true\n"));
    assert!(detail(&bad).contains("unknown"), "{}", detail(&bad));
}

// frob:ticket 01M4CXR2R5R3FK8RQS1JJB0WF7
// frob:tests crates/crunk-spec/src/validate.rs::palette
#[test]
fn palette_modes_overlay_declared_names_and_reject_unknown_ones() {
    let ok_spec = valid_spec(&swap(
        "[palette.roles]",
        "[palette.modes.dark]\nink = \"#ffffff\"\n\n[palette.roles]",
    ));
    assert_eq!(ok_spec.palette_modes.len(), 1);
    assert!(ok_spec.palette_modes["dark"].contains_key("ink"));
    let bad = err(&swap(
        "[palette.roles]",
        "[palette.modes.dark]\nnope = \"#fff\"\n\n[palette.roles]",
    ));
    assert!(
        format!("{bad}").contains("not a declared palette name"),
        "{bad}"
    );
}

// frob:ticket 01M5WAN9GG0E1M9PM16B3EMY2Z
// frob:tests crates/crunk-spec/src/load.rs::load_spec
#[test]
fn a_rules_table_loads_without_error() {
    assert_eq!(
        valid_spec(&with("[rules]\nramp = false")),
        valid_spec(&with(""))
    );
}

// frob:tests crates/crunk-spec/src/model.rs::DesignSpec.platforms_for
// frob:tests crates/crunk-spec/src/model.rs::DesignSpec.cell_triples
#[test]
fn cell_triples_expand_tags_in_declaration_order() {
    let screen = "[[screen]]\nid = \"home\"\nentry = \"/\"\napplies_to = [\"tag:d\", \"mob\"]\n[[screen.states]]\nid = \"a\"\n[[screen.states]]\nid = \"b\"\napplies_to = [\"tag:m\"]\ndiff_against = \"a\"\n";
    let spec = valid_spec(&gallery(screen));
    let cell = |s: &str, p: &str| ("home".to_owned(), s.to_owned(), p.to_owned());
    assert_eq!(
        spec.cell_triples(),
        [cell("a", "desk"), cell("a", "mob"), cell("b", "mob")]
    );
    assert_eq!(spec.platforms_for(None), ["desk", "mob"]);
    assert_eq!(spec.platforms_for(Some(&vec!["tag:m".to_owned()])), ["mob"]);
}

// frob:ticket 01M5EF4AH2KXS5K18WQPAQ4JC0
// frob:tests crates/crunk-spec/src/load.rs::load_spec
// frob:tests crates/crunk-spec/src/screen_file.rs::load_screen_files
#[test]
fn screen_file_is_merged_into_spec_screens() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("crunk.toml"), full()).unwrap();
    let screens = dir.path().join("design/screens");
    std::fs::create_dir_all(&screens).unwrap();
    std::fs::write(
        screens.join("zeta.screen.toml"),
        "id = \"zeta\"\nentry = \"/z\"\n[[states]]\nid = \"default\"\n",
    )
    .unwrap();
    std::fs::write(screens.join("bad.screen.toml"), "id = 3").unwrap();
    let spec = load_spec(dir.path()).unwrap();
    assert!(spec.screens.contains_key("zeta"));
    assert_eq!(spec.screens["zeta"].entry, "/z");
    // The invalid file is not silently dropped: it is recorded on the spec.
    assert_eq!(spec.load_problems.len(), 1);
    assert_eq!(spec.load_problems[0].path, "design/screens/bad.screen.toml");
    assert!(spec.load_problems[0].message.contains("invalid"));
}

// frob:ticket 01M9PTHPVGRNGWDG3SPRPFHRNA
// frob:tests crates/crunk-spec/src/load.rs::duplicate_screen_origin
#[test]
fn a_screen_id_in_crunk_toml_and_in_a_screen_file_names_both_places() {
    let dir = tempfile::tempdir().unwrap();
    let both = format!(
        "{}\n[[screen]]\nid = \"dupe\"\nentry = \"/\"\n[[screen.states]]\nid = \"a\"\n",
        full()
    );
    std::fs::write(dir.path().join("crunk.toml"), both).unwrap();
    let screens = dir.path().join("design/screens");
    std::fs::create_dir_all(&screens).unwrap();
    let file = "id = \"dupe\"\nentry = \"/\"\n[[states]]\nid = \"default\"\n";
    std::fs::write(screens.join("dupe.screen.toml"), file).unwrap();
    let e = load_spec(dir.path()).unwrap_err().to_string();
    assert!(e.contains("duplicate screen id `dupe`"), "{e}");
    assert!(e.contains("crunk.toml [[screen]]"), "{e}");
    assert!(e.contains("design/screens/dupe.screen.toml"), "{e}");
    // Negative twin: the file alone is not a duplicate.
    std::fs::write(dir.path().join("crunk.toml"), full()).unwrap();
    assert!(load_spec(dir.path()).is_ok());
}

// frob:tests crates/crunk-spec/src/screen_file.rs::load_screen_files
#[test]
fn unreadable_screen_file_is_recorded_not_skipped() {
    let dir = tempfile::tempdir().unwrap();
    let screens = dir.path().join("design/screens");
    std::fs::create_dir_all(&screens).unwrap();
    std::fs::write(screens.join("bin.screen.toml"), [0xff_u8, 0xfe, 0x00]).unwrap();
    let (loaded, problems) = crunk_spec::load_screen_files(dir.path());
    assert!(loaded.is_empty());
    assert_eq!(problems.len(), 1);
    assert!(problems[0].message.contains("unreadable"), "{problems:?}");
}

fn non_finite_scale_entry_is_refused(bad: &str) {
    let e = err(&swap("radii = [0, 4, 8, 16]", &format!("radii = [{bad}]")));
    assert!(
        detail(&e).contains("[scales].radii"),
        "{bad}: {}",
        detail(&e)
    );
    let e = err(&swap(
        "radii = [0, 4, 8, 16]",
        &format!("radii = [0, 4]\nsizes = [{bad}]"),
    ));
    assert!(
        detail(&e).contains("[scales].sizes"),
        "{bad}: {}",
        detail(&e)
    );
}

// frob:tests crates/crunk-spec/src/validate.rs::scales
#[test]
fn a_nan_scale_entry_is_refused_even_alone() {
    non_finite_scale_entry_is_refused("nan");
}

// frob:tests crates/crunk-spec/src/validate.rs::scales
#[test]
fn a_inf_scale_entry_is_refused_even_alone() {
    non_finite_scale_entry_is_refused("inf");
}

// frob:tests crates/crunk-spec/src/validate.rs::scales
#[test]
fn a_negative_inf_scale_entry_is_refused_even_alone() {
    non_finite_scale_entry_is_refused("-inf");
}

fn bad_role_floor_is_refused(bad: &str) {
    let e = err(&swap(
        "body = [\"ink\", \"paper\"]",
        &format!("body = {{ pair = [\"ink\", \"paper\"], floor = {bad} }}"),
    ));
    assert!(
        detail(&e).contains("floor must be > 0"),
        "{bad}: {}",
        detail(&e)
    );
}

// frob:tests crates/crunk-spec/src/validate.rs::roles
#[test]
fn a_nan_role_floor_is_refused() {
    bad_role_floor_is_refused("nan");
}

// frob:tests crates/crunk-spec/src/validate.rs::roles
#[test]
fn a_infinite_role_floor_is_refused() {
    bad_role_floor_is_refused("inf");
}

// frob:tests crates/crunk-spec/src/validate.rs::roles
#[test]
fn a_negative_role_floor_is_refused() {
    bad_role_floor_is_refused("-1");
}

fn bad_color_tolerance_is_refused(bad: &str) {
    let e = err(&swap(
        "color_tolerance = 8.0",
        &format!("color_tolerance = {bad}"),
    ));
    assert!(
        detail(&e).contains("color_tolerance must be greater than 0"),
        "{bad}: {}",
        detail(&e)
    );
}

// frob:tests crates/crunk-spec/src/validate.rs::lint
#[test]
fn a_nan_color_tolerance_is_refused() {
    bad_color_tolerance_is_refused("nan");
}

// frob:tests crates/crunk-spec/src/validate.rs::lint
#[test]
fn a_infinite_color_tolerance_is_refused() {
    bad_color_tolerance_is_refused("inf");
}

// frob:tests crates/crunk-spec/src/validate.rs::lint
#[test]
fn a_zero_color_tolerance_is_refused() {
    bad_color_tolerance_is_refused("0");
}

fn non_finite_platform_param_is_refused(extra: &str, needle: &str) {
    let e = err(&with(&format!(
        "[[platform]]\nid = \"a\"\nrenderer = \"web\"\nengine = \"chromium\"\nviewport = {{ width = 10, height = 10 }}\n{extra}\n"
    )));
    assert!(detail(&e).contains(needle), "{extra}: {}", detail(&e));
}

// frob:tests crates/crunk-spec/src/validate.rs::platforms
#[test]
fn a_nan_device_scale_is_refused() {
    non_finite_platform_param_is_refused("device_scale = nan", "device_scale");
}

// frob:tests crates/crunk-spec/src/validate.rs::platforms
#[test]
fn an_infinite_device_scale_is_refused() {
    non_finite_platform_param_is_refused("device_scale = inf", "device_scale");
}

// frob:tests crates/crunk-spec/src/validate.rs::platforms
#[test]
fn a_nan_cpu_throttle_is_refused() {
    non_finite_platform_param_is_refused("cpu_throttle = nan", "cpu_throttle");
}

// frob:tests crates/crunk-spec/src/validate.rs::platforms
#[test]
fn an_infinite_cpu_throttle_is_refused() {
    non_finite_platform_param_is_refused("cpu_throttle = inf", "cpu_throttle");
}

// frob:tests crates/crunk-spec/src/validate.rs::platforms
#[test]
fn a_nan_network_download_is_refused() {
    non_finite_platform_param_is_refused(
        "network_throttle = { download = nan, upload = 1 }",
        "download and upload",
    );
}

// frob:tests crates/crunk-spec/src/validate.rs::platforms
#[test]
fn a_nan_network_latency_is_refused() {
    non_finite_platform_param_is_refused(
        "network_throttle = { download = 1, upload = 1, latency = nan }",
        "latency",
    );
}

fn overlapping_tokens_header_is_refused(header: &str) {
    let e = err(&with(&format!("[tokens]\nheader = \"{header}\"")));
    assert!(
        detail(&e).contains("header must"),
        "{header}: {}",
        detail(&e)
    );
}

// frob:tests crates/crunk-spec/src/validate.rs::tokens
#[test]
fn a_header_that_is_an_opener_and_a_slash_is_refused() {
    overlapping_tokens_header_is_refused("/*/");
}

// frob:tests crates/crunk-spec/src/validate.rs::tokens
#[test]
fn a_header_that_is_a_bare_opener_is_refused() {
    overlapping_tokens_header_is_refused("/*");
}

// frob:tests crates/crunk-spec/src/validate.rs::tokens
#[test]
fn a_header_that_is_a_bare_closer_is_refused() {
    overlapping_tokens_header_is_refused("*/");
}

// frob:tests crates/crunk-spec/src/validate.rs::tokens
#[test]
fn a_header_that_is_an_empty_comment_is_accepted() {
    assert_eq!(
        valid_spec(&with("[tokens]\nheader = \"/**/\""))
            .tokens
            .header,
        "/**/"
    );
}

// frob:tests crates/crunk-spec/src/validate.rs::screens
#[test]
fn a_repeated_inline_state_id_is_refused() {
    let e = err(&gallery(
        "[[screen]]\nid = \"home\"\nentry = \"/\"\n[[screen.states]]\nid = \"a\"\n[[screen.states]]\nid = \"a\"\n",
    ));
    assert!(
        detail(&e).contains("duplicate state id `a`"),
        "{}",
        detail(&e)
    );
}

fn bad_root_font_size_is_refused(bad: &str) {
    let e = err(&swap(
        "root_font_size = 16",
        &format!("root_font_size = {bad}"),
    ));
    assert!(
        detail(&e).contains("root_font_size"),
        "{bad}: {}",
        detail(&e)
    );
}

// frob:tests crates/crunk-spec/src/validate.rs::project
#[test]
fn a_zero_root_font_size_is_refused() {
    bad_root_font_size_is_refused("0");
}

// frob:tests crates/crunk-spec/src/validate.rs::project
#[test]
fn a_negative_root_font_size_is_refused() {
    bad_root_font_size_is_refused("-16");
}

// frob:tests crates/crunk-spec/src/validate.rs::project
#[test]
fn a_nan_root_font_size_is_refused() {
    bad_root_font_size_is_refused("nan");
}

// frob:tests crates/crunk-spec/src/validate.rs::project
#[test]
fn a_infinite_root_font_size_is_refused() {
    bad_root_font_size_is_refused("inf");
}

fn escaping_path_is_refused_everywhere(bad: &str) {
    let e = err(&swap(
        "css_root = \"styles\"",
        &format!("css_root = '{bad}'"),
    ));
    assert!(detail(&e).contains("css_root"), "{bad}: {}", detail(&e));
    let e = err(&with(&format!("[tokens]\njson_file = '{bad}'")));
    assert!(detail(&e).contains("json_file"), "{bad}: {}", detail(&e));
    let e = err(&with(&format!("[tailwind]\ntokens_file = '{bad}'")));
    assert!(detail(&e).contains("tokens_file"), "{bad}: {}", detail(&e));
}

// frob:tests crates/crunk-spec/src/validate.rs::contained
#[test]
fn configured_paths_may_not_be_a_rooted_path() {
    escaping_path_is_refused_everywhere(&format!("{}etc/x", '/'));
}

// frob:tests crates/crunk-spec/src/validate.rs::contained
#[test]
fn configured_paths_may_not_be_a_unc_path() {
    escaping_path_is_refused_everywhere(&format!("{0}{0}srv{0}x", '\\'));
}

// frob:tests crates/crunk-spec/src/validate.rs::contained
#[test]
fn configured_paths_may_not_be_a_parent_path() {
    escaping_path_is_refused_everywhere("../x");
}

// frob:tests crates/crunk-spec/src/validate.rs::contained
#[test]
fn configured_paths_may_not_be_a_path_that_climbs_after_a_segment() {
    escaping_path_is_refused_everywhere("a/../../x");
}

// frob:tests crates/crunk-spec/src/validate.rs::contained
#[test]
fn configured_paths_may_not_be_a_drive_path() {
    escaping_path_is_refused_everywhere(&format!("{}:/x", 'C'));
}

// frob:tests crates/crunk-spec/src/validate.rs::contained
#[test]
fn configured_paths_may_not_be_a_drive_relative_path() {
    escaping_path_is_refused_everywhere("C:x");
}

// frob:tests crates/crunk-spec/src/validate.rs::contained
#[test]
fn a_css_root_that_stays_inside_the_project_is_kept() {
    let spec = valid_spec(&swap("css_root = \"styles\"", "css_root = \"a/../b/./c\""));
    assert_eq!(spec.project.css_root, "a/../b/./c");
}

// The tokens file resolves against css_root, so it may climb out of it but not the project.
// frob:tests crates/crunk-spec/src/validate.rs::contained
#[test]
fn a_tokens_file_may_not_climb_out_of_the_project() {
    let e = err(&swap(
        "tokens_file = \"tokens.css\"",
        "tokens_file = \"../../up.css\"",
    ));
    assert!(detail(&e).contains("tokens_file"), "{}", detail(&e));
}

// frob:tests crates/crunk-spec/src/validate.rs::contained
#[test]
fn an_absolute_tokens_file_is_refused() {
    let e = err(&swap(
        "tokens_file = \"tokens.css\"",
        "tokens_file = '/abs.css'",
    ));
    assert!(detail(&e).contains("tokens_file"), "{}", detail(&e));
}

// frob:ticket 01M912BCVEZBNHAVBT4J83C68P
// frob:tests crates/crunk-spec/src/load.rs::parse_spec
#[test]
fn a_declared_phase_is_an_accepted_top_level_key() {
    let spec = valid_spec(&format!("phase = \"live\"\n{}", full()));
    assert_eq!(spec.project.css_root, "styles");
}

// frob:ticket 01M912BCVEZBNHAVBT4J83C68P
// frob:tests crates/crunk-spec/src/load.rs::parse_spec
#[test]
fn an_unknown_phase_is_refused_with_the_four_values() {
    let e = err(&format!("phase = \"gamma\"\n{}", full()));
    assert_eq!(e.key(), Some("phase"));
    assert!(detail(&e).contains("live"), "{}", detail(&e));
}

// frob:ticket 01M91AVGMR77BG951ZRM8S495S
// frob:tests crates/crunk-spec/src/validate.rs::platforms
#[test]
fn a_platform_id_that_climbs_out_of_a_directory_is_refused() {
    let e = err(&with(
        "[[platform]]\nid = \"../../evil\"\nrenderer = \"web\"\nengine = \"chromium\"\nviewport = { width = 1280, height = 800 }\n",
    ));
    assert!(
        detail(&e).contains("platform id must match"),
        "{}",
        detail(&e)
    );
}

// frob:ticket 01M91AVGMR77BG951ZRM8S495S
// frob:tests crates/crunk-spec/src/validate.rs::platforms
#[test]
fn a_platform_id_with_an_uppercase_letter_is_refused() {
    let e = err(&with(
        "[[platform]]\nid = \"Desk\"\nrenderer = \"web\"\nengine = \"chromium\"\nviewport = { width = 1280, height = 800 }\n",
    ));
    assert!(
        detail(&e).contains("platform id must match"),
        "{}",
        detail(&e)
    );
}
