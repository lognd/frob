//! TW001-TW005 and TOKENS001 beyond the rule pages: the utility grammar, the messages, Unresolved
//! utilities, and the tokens drift messages.

// frob:ticket 01M43ATBY4CHA4FYVC7BWK6MXR

use crate::support;

use crunk_rules::rules::{
    tokens001::Tokens001, tw001::Tw001, tw002::Tw002, tw003::Tw003, tw004::Tw004, tw005::Tw005,
};
use crunk_rules::tailwind::{
    TailwindFacts, alpha_parts, arbitrary_prefix, category_split, length_family,
    resolve_tailwind_vars, split_family_stem, strip_alpha,
};
use crunk_rules::tokens_drift::drift_message;
use crunk_tokens::export::Status;
use gob_rules::{RepoRule, Severity};

struct Silent<'a>(&'a support::Project, &'a TailwindFacts);
impl crunk_rules::CrunkHost for Silent<'_> {
    fn spec(&self) -> Option<&crunk_spec::DesignSpec> {
        Some(&self.0.spec)
    }
    fn styles(&self) -> Option<&crunk_ingest::ProjectStyles> {
        Some(&self.0.styles)
    }
    fn tailwind(&self) -> Option<&TailwindFacts> {
        Some(self.1)
    }
}

/// A host with a spec and styles but no Tailwind facts collected.
struct NoFacts<'a>(&'a support::Project);
impl crunk_rules::CrunkHost for NoFacts<'_> {
    fn spec(&self) -> Option<&crunk_spec::DesignSpec> {
        Some(&self.0.spec)
    }
    fn styles(&self) -> Option<&crunk_ingest::ProjectStyles> {
        Some(&self.0.styles)
    }
}

fn tsx(classes: &str, config: Option<&str>) -> support::Project {
    support::project(
        "src/Card.tsx",
        &format!("export const Card = () => <div className=\"{classes}\" />;\n"),
        config,
    )
}

// frob:tests crates/crunk-rules/src/tailwind/mod.rs::arbitrary_prefix
#[test]
fn the_arbitrary_form_is_a_dashed_prefix_then_a_bracket() {
    assert_eq!(arbitrary_prefix("p-[13px]"), Some("p"));
    assert_eq!(arbitrary_prefix("-z-[5]"), Some("-z"));
    assert_eq!(arbitrary_prefix("min-w-[10px]"), Some("min-w"));
    assert_eq!(arbitrary_prefix("p-4"), None);
    assert_eq!(arbitrary_prefix("p-[]"), None);
    assert_eq!(arbitrary_prefix("P-[1px]"), None);
}

// frob:tests crates/crunk-rules/src/tailwind/mod.rs::alpha_parts
// frob:tests crates/crunk-rules/src/tailwind/mod.rs::strip_alpha
#[test]
fn an_alpha_modifier_is_a_trailing_slash_and_digits() {
    assert_eq!(alpha_parts("bg-x/50"), Some(("bg-x", "50")));
    assert_eq!(alpha_parts("w-1/2"), Some(("w-1", "2")));
    assert_eq!(alpha_parts("bg-x/"), None);
    assert_eq!(alpha_parts("bg-x/a"), None);
    assert_eq!(strip_alpha("bg-black/10"), "bg-black");
    assert_eq!(strip_alpha("bg-black"), "bg-black");
}

// frob:tests crates/crunk-rules/src/tailwind/mod.rs::category_split
// frob:tests crates/crunk-rules/src/tailwind/mod.rs::split_family_stem
#[test]
fn family_stems_keep_compound_prefixes_and_negation_whole() {
    assert_eq!(category_split("bg-red-500"), Some(("bg", "red-500")));
    assert_eq!(category_split("flex"), None);
    assert_eq!(
        split_family_stem("min-h-9"),
        Some(("min-h".to_owned(), "9"))
    );
    assert_eq!(split_family_stem("-z-10"), Some(("-z".to_owned(), "10")));
    assert_eq!(split_family_stem("p-4"), Some(("p".to_owned(), "4")));
    assert_eq!(split_family_stem("flex"), None);
}

// frob:tests crates/crunk-rules/src/rules/tw001.rs::Tw001
#[test]
fn tw001_messages_name_the_neighbours_the_token_and_the_layers() {
    let f = support::run::<Tw001>(&tsx("p-[13px] bg-[#123456] z-[99] max-h-[32dvh]", None));
    let messages: Vec<&str> = f.iter().map(|f| f.message.as_str()).collect();
    assert!(messages.contains(&"arbitrary value 'p-[13px]' is off the scale; between var(--space-12) and var(--space-16)"), "{messages:?}");
    assert!(
        messages.iter().any(|m| m.starts_with(
            "arbitrary value 'bg-[#123456]' is not a palette color; nearest is var(--color-"
        ) || m.contains("nearest is --color-")
            || m.contains("not a palette color")),
        "{messages:?}"
    );
    assert!(
        messages.contains(
            &"arbitrary value 'z-[99]' is z-index 99, not among declared layers [0, 100, 200, 300]"
        ),
        "{messages:?}"
    );
    assert!(
        messages
            .iter()
            .any(|m| m.contains("'max-h' is a governed scale family")),
        "{messages:?}"
    );
    assert_eq!(f[0].severity, Severity::Error);
}

// frob:ticket 01M9MHQ25W3TDT3TFVTJ0580BN
// frob:tests crates/crunk-rules/src/rules/tw001.rs::Tw001
#[test]
fn tw001_spans_the_class_deep_in_a_multi_line_class_name() {
    let text = "export const Card = () => (\n  <div\n    className=\"flex\n      gap-2 p-[13px]\n      mt-1\"\n  />\n);\n";
    let f = support::run::<Tw001>(&support::project("src/Card.tsx", text, None));
    assert_eq!(f.len(), 1, "{f:?}");
    let range = f[0].span.expect("located").range;
    let (start, end) = (range.start().to_usize(), range.end().to_usize());
    assert_eq!(&text[start..end], "p-[13px]");
}

// frob:ticket 01M9GN6QX3QE53JDR9H6FGDY1N
// frob:tests crates/crunk-rules/src/rules/tw001.rs::Tw001
// frob:tests crates/crunk-rules/src/tailwind/mod.rs::resolve_tailwind_vars
#[test]
fn tw001_judges_a_colour_read_through_an_opacity_var() {
    let f = support::run::<Tw001>(&tsx("bg-[#123456]", None));
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(
        f[0].message
            .starts_with("arbitrary value 'bg-[#123456]' is not a palette color; nearest is "),
        "{}",
        f[0].message
    );
}

// frob:ticket 01M9GN6QX3QE53JDR9H6FGDY1N
// frob:tests crates/crunk-rules/src/rules/tw001.rs::Tw001
// frob:tests crates/crunk-rules/src/tailwind/mod.rs::length_family
#[test]
fn tw001_judges_directional_spacing_prefixes() {
    let f = support::run::<Tw001>(&tsx("mt-[13px] px-[13px]", None));
    let messages: Vec<&str> = f.iter().map(|f| f.message.as_str()).collect();
    for utility in ["mt-[13px]", "px-[13px]"] {
        assert!(
            messages.contains(&format!("arbitrary value '{utility}' is off the scale; between var(--space-12) and var(--space-16)").as_str()),
            "{messages:?}"
        );
    }
}

// frob:ticket 01M9MHPVRMWHG18PBFNQ25VB1N
// frob:tests crates/crunk-rules/src/rules/tw001.rs::length_message
#[test]
fn tw001_leaves_a_length_read_through_a_token_var_alone() {
    let f = support::run::<Tw001>(&tsx("p-[var(--space-8)] mt-[var(--space-8)]", None));
    assert!(f.is_empty(), "{f:?}");
}

// frob:ticket 01M9GN6QX3QE53JDR9H6FGDY1N
// frob:tests crates/crunk-rules/src/rules/tw001.rs::scale_edge_message
#[test]
fn tw001_names_one_step_when_the_value_is_past_the_end_of_the_scale() {
    let f = support::run::<Tw001>(&tsx("mt-[999px]", None));
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(
        f[0].message
            .contains("is off the scale; above the largest step var(--space-"),
        "{}",
        f[0].message
    );
    assert!(!f[0].message.contains("between"), "{}", f[0].message);
}

// frob:tests crates/crunk-rules/src/tailwind/mod.rs::length_family
#[test]
fn a_length_family_drops_the_negation_dash_and_knows_directional_prefixes() {
    // frob:ticket 01M9GN6QX3QE53JDR9H6FGDY1N
    assert_eq!(length_family("-mt"), Some("mt"));
    assert_eq!(length_family("gap-x"), Some("gap-x"));
    assert_eq!(length_family("bg"), None);
}

// frob:tests crates/crunk-rules/src/tailwind/mod.rs::resolve_tailwind_vars
#[test]
fn tailwind_vars_resolve_from_its_own_declarations_or_fallback_only() {
    // frob:ticket 01M9GN6QX3QE53JDR9H6FGDY1N
    let decl = |property: &str, value: &str| crunk_tailwind::runtime::ClassDeclaration {
        property: property.to_owned(),
        value: value.to_owned(),
        selector: String::new(),
        at_rules: Vec::new(),
    };
    let decls = [decl("--tw-bg-opacity", "0.5")];
    assert_eq!(
        resolve_tailwind_vars("rgb(1 2 3 / var(--tw-bg-opacity))", &decls),
        "rgb(1 2 3 / 0.5)"
    );
    assert_eq!(
        resolve_tailwind_vars("rgb(1 2 3 / var(--tw-x-opacity, 1))", &decls),
        "rgb(1 2 3 / 1)"
    );
    assert_eq!(
        resolve_tailwind_vars("var(--color-ink)", &decls),
        "var(--color-ink)"
    );
    assert_eq!(
        resolve_tailwind_vars("var(--tw-open", &decls),
        "var(--tw-open"
    );
}

// frob:tests crates/crunk-rules/src/rules/tw001.rs::Tw001
// frob:tests crates/crunk-rules/src/tailwind/mod.rs::TailwindFacts.unanswered
#[test]
fn a_utility_tailwind_did_not_answer_for_is_unresolved_not_clean() {
    let host = tsx("p-[13px]", None);
    let silent = TailwindFacts::new(
        &host.spec,
        indexmap::IndexMap::default(),
        Vec::new(),
        Some("static mode requested".to_owned()),
    );
    assert_eq!(silent.unanswered(), Some("static mode requested"));
    let wrapped = Silent(&host, &silent);
    let emitted = gob_rules::run_repo::<Tw001, Silent<'_>>(&Tw001, &wrapped);
    assert_eq!(emitted.len(), 1);
    let mut files = gob_text::FileInterner::new();
    let finding = emitted
        .into_iter()
        .next()
        .expect("one")
        .into_located_finding(<Tw001 as gob_rules::RuleDecl>::DEF, &mut files);
    assert!(
        finding
            .message
            .contains("unresolved-by-tailwind (static mode requested)"),
        "{}",
        finding.message
    );
}

// frob:tests crates/crunk-rules/src/rules/tw002.rs::Tw002
#[test]
fn tw002_is_inapplicable_without_a_tailwind_config() {
    assert!(Tw002.inapplicable(&tsx("p-4", None)).is_some());
    assert!(
        Tw002
            .inapplicable(&tsx("p-4", Some("tw-theme-plain")))
            .is_none()
    );
    let f = support::run::<Tw002>(&tsx("p-4", Some("tw-theme-broken")));
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(
        f[0].message,
        "tailwind theme entry 'brand' maps to var(--color-missing) which is not an exported token"
    );
}

// frob:tests crates/crunk-rules/src/rules/tw003.rs::Tw003
#[test]
fn tw003_names_the_entry_its_mapping_and_warns() {
    let f = support::run::<Tw003>(&tsx("bg-brand/50", Some("tw-theme-plain")));
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(f[0].severity, Severity::Error);
    assert!(
        f[0].message
            .contains("tw_theme entry 'brand' maps to '#2f6fed'")
    );
}

// frob:tests crates/crunk-rules/src/rules/tw004.rs::Tw004
#[test]
fn tw004_names_the_default_colour_and_the_nearest_token() {
    let f = support::run::<Tw004>(&tsx("bg-red-500", None));
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].message.starts_with("utility 'bg-red-500' resolves to Tailwind's default color 'red-500' (#ef4444), not the project theme; nearest is "), "{}", f[0].message);
}

// frob:tests crates/crunk-rules/src/rules/tw005.rs::Tw005
#[test]
fn tw005_spares_a_default_key_that_lands_on_the_declared_scale() {
    let f = support::run::<Tw005>(&tsx("p-5 p-3 inset-0 z-10 text-center", None));
    let messages: Vec<&str> = f.iter().map(|f| f.message.as_str()).collect();
    assert_eq!(messages.len(), 2, "{messages:?}");
    assert!(
        messages
            .iter()
            .any(|m| m.contains("'p-5'") && m.contains("spacing scale (key '5')"))
    );
    assert!(
        messages
            .iter()
            .any(|m| m.contains("'z-10'") && m.contains("zIndex scale"))
    );
}

// frob:ticket 01M9NAYM51GK4R749VTHYDQ1YD
// frob:tests crates/crunk-rules/src/rules/tw005.rs::Tw005
#[test]
fn tw005_spans_the_class_deep_in_a_multi_line_class_name() {
    let text = "export const Card = () => (\n  <div\n    className=\"flex\n      gap-2 p-5\n      mt-1\"\n  />\n);\n";
    let f = support::run::<Tw005>(&support::project("src/Card.tsx", text, None));
    assert_eq!(f.len(), 1, "{f:?}");
    let range = f[0].span.expect("located").range;
    let (start, end) = (range.start().to_usize(), range.end().to_usize());
    assert_eq!(&text[start..end], "p-5");
}

// frob:tests crates/crunk-rules/src/tokens_drift.rs::drift_message
#[test]
fn drift_messages_name_the_status_and_the_banner_only_case() {
    assert_eq!(
        drift_message(Status::Missing, false),
        "tokens file missing; run `crunk tokens` to regenerate"
    );
    assert_eq!(
        drift_message(Status::Drifted, false),
        "tokens file drifted; run `crunk tokens` to regenerate"
    );
    assert!(
        drift_message(Status::Drifted, true).contains("only the generated banner line differs")
    );
}

// frob:tests crates/crunk-rules/src/tokens_drift.rs::check
// frob:tests crates/crunk-rules/src/tokens_drift.rs::findings
#[test]
fn tokens001_names_the_drifted_file() {
    let host = support::project("styles/app.css", ".a { margin: 0; }\n", None);
    let f = support::run::<Tokens001>(&host);
    assert!(
        f.iter()
            .any(|f| f.message == "tokens file drifted; run `crunk tokens` to regenerate"),
        "{f:?}"
    );
    let current = support::project(
        "styles/app.css",
        ".a { margin: 0; }\n",
        Some("tokens-current"),
    );
    assert!(support::run::<Tokens001>(&current).is_empty());
}

// frob:tests crates/crunk-rules/src/tailwind/mod.rs::scale_and_token
// frob:tests crates/crunk-rules/src/tailwind/mod.rs::unresolved_message
// frob:tests crates/crunk-rules/src/tailwind/mod.rs::TailwindFacts.class
// frob:tests crates/crunk-rules/src/tailwind/mod.rs::TailwindFacts.fingerprint
#[test]
fn facts_answer_per_utility_and_fingerprint_stably() {
    let host = tsx("p-[13px]", None);
    let (scale, token) = crunk_rules::tailwind::scale_and_token(&host.spec, "rounded", 8.0);
    assert_eq!(scale, host.spec.scales.radii);
    assert_eq!(token, "--radius-8");
    assert!(matches!(
        host.tailwind.class("p-[13px]"),
        crunk_rules::tailwind::ClassState::Valid(_)
    ));
    assert!(matches!(
        host.tailwind.class("not-asked"),
        crunk_rules::tailwind::ClassState::Unresolved(_)
    ));
    assert_eq!(host.tailwind.fingerprint(), host.tailwind.fingerprint());
    assert_eq!(
        crunk_rules::tailwind::unresolved_message("x", "why"),
        "utility 'x' is unresolved-by-tailwind (why); skipped rather than guessed from its name"
    );
}

// frob:tests crates/crunk-rules/src/tailwind/mod.rs::missing_facts
// frob:tests crates/crunk-rules/src/host.rs::CrunkHost.tailwind
#[test]
fn the_tw_rules_need_collected_tailwind_facts() {
    use crunk_rules::CrunkHost;
    use crunk_rules::tailwind::missing_facts;
    let project = tsx("p-4", None);
    assert!(CrunkHost::tailwind(&project).is_some());
    assert_eq!(missing_facts(&project), None);
    let bare = NoFacts(&project);
    assert!(
        CrunkHost::tailwind(&bare).is_none(),
        "the default host collects none"
    );
    assert_eq!(
        missing_facts(&bare),
        Some("no Tailwind facts were collected".to_owned())
    );
}

// frob:tests crates/crunk-rules/src/rules/tw003.rs::Tw003
#[test]
fn a_width_fraction_is_not_an_alpha_modifier() {
    let host = tsx("w-1/2", None);
    let theme = indexmap::IndexMap::from([("1".to_owned(), "0.25rem".to_owned())]);
    let facts = TailwindFacts::new(&host.spec, theme, Vec::new(), None);
    let wrapped = Silent(&host, &facts);
    assert!(gob_rules::run_repo::<Tw003, Silent<'_>>(&Tw003, &wrapped).is_empty());
}

// frob:tests crates/crunk-rules/src/rules/tw003.rs::Tw003
#[test]
fn a_colour_alpha_modifier_on_a_plain_mapping_still_fires() {
    let host = tsx("bg-brand/50", None);
    let theme = indexmap::IndexMap::from([("brand".to_owned(), "#2f6fed".to_owned())]);
    let facts = TailwindFacts::new(&host.spec, theme, Vec::new(), None);
    let wrapped = Silent(&host, &facts);
    assert_eq!(
        gob_rules::run_repo::<Tw003, Silent<'_>>(&Tw003, &wrapped).len(),
        1
    );
}
