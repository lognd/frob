//! Corpus tests for the shape NEAT rules: each bug fires its rule, each fix is quiet.

// frob:ticket 01M59QKE60PDB1GDWTDEBAQ4JG

use gob_languages::Language;
use grimble_lints::neat::{Options, Report, Rule, scan, scan_at};

fn opts() -> Options {
    Options::from_config(&[
        ("max_fn_lines", "4"),
        ("max_cognitive", "3"),
        ("raw_loop_statements", "2"),
        ("magic_values", "true"),
        ("require_effects", "true"),
    ])
    .expect("valid table")
}

fn run(src: &str) -> Report {
    scan(Language::Rust, src, &opts()).expect("corpus file parses")
}

fn fires(r: &Report, rule: Rule) -> bool {
    r.findings.iter().any(|f| f.rule == rule)
}

macro_rules! pair {
    ($name:ident, $rule:expr, $stem:literal) => {
        // frob:tests crates/grimble-lints/src/neat/mod.rs::scan
        #[test]
        fn $name() {
            let bug = run(include_str!(concat!(
                "../corpus/neat/shape/",
                $stem,
                "_bug.rs"
            )));
            assert!(fires(&bug, $rule), "{bug:?}");
            let fixed = run(include_str!(concat!(
                "../corpus/neat/shape/",
                $stem,
                "_fixed.rs"
            )));
            assert!(!fires(&fixed, $rule), "{fixed:?}");
        }
    };
}

pair!(neat001_long_function, Rule::FunctionTooLong, "neat001");
pair!(neat002_param_count, Rule::TooManyParams, "neat002");
pair!(neat003_bool_flag, Rule::BooleanFlagParam, "neat003");
pair!(neat004_nesting, Rule::NestingTooDeep, "neat004");
pair!(neat005_cognitive, Rule::CognitiveComplexity, "neat005");
pair!(neat006_raw_loop, Rule::RawLoop, "neat006");
pair!(neat007_section_comment, Rule::SectionComment, "neat007");
pair!(neat008_param_object, Rule::ParamObjectCandidate, "neat008");
pair!(neat009_magic_value, Rule::MagicValue, "neat009");
pair!(
    neat011_effects_undeclared,
    Rule::EffectsUndeclared,
    "neat011"
);
pair!(neat012_hidden_state, Rule::HiddenStateRead, "neat012");
pair!(neat013_ambient_call, Rule::AmbientSourceCall, "neat013");
pair!(neat030_thin_hook, Rule::ThinHook, "neat030");

// frob:tests crates/grimble-lints/src/neat/mod.rs::scan_at
#[test]
fn core_paths_make_unclaimed_units_honest() {
    let src = "fn f() { let _ = std::env::var(\"X\"); }\n";
    let o = Options::from_config(&[("core_paths", "src/core/")]).expect("valid");
    let core = scan_at(Language::Rust, "crates/x/src/core/a.rs", src, &o).expect("parses");
    assert!(fires(&core, Rule::EffectCeilingExceeded), "{core:?}");
    let other = scan_at(Language::Rust, "crates/x/src/shell/a.rs", src, &o).expect("parses");
    assert!(!fires(&other, Rule::EffectCeilingExceeded), "{other:?}");
}

// frob:tests crates/grimble-lints/src/neat/mod.rs::scan
#[test]
fn defaults_keep_the_off_rules_quiet() {
    let bug = scan(
        Language::Rust,
        include_str!("../corpus/neat/shape/neat009_bug.rs"),
        &Options::default(),
    )
    .expect("parses");
    assert!(!fires(&bug, Rule::MagicValue));
}

// frob:tests crates/grimble-lints/src/neat/mod.rs::scan
#[test]
fn a_body_nested_past_the_parse_cap_is_refused_before_any_walk() {
    let n = 20_000;
    let src = format!(
        "fn f(x: bool) {{ {}{} }}\n",
        "if x { ".repeat(n),
        "}".repeat(n)
    );
    let err = scan(Language::Rust, &src, &opts()).expect_err("too deep to parse");
    assert!(err.to_string().contains("over the cap"), "{err}");
}

// frob:tests crates/grimble-lints/src/neat/mod.rs::scan
#[test]
fn the_first_unit_sharing_enough_parameters_is_the_named_twin() {
    let src = "fn a(x: u8, y: u8, z: u8) {}\nfn b(x: u8, y: u8, z: u8) {}\nfn c(x: u8, y: u8, z: u8, w: u8) {}\n";
    let r = run(src);
    let msgs: Vec<&str> = r
        .findings
        .iter()
        .filter(|f| f.rule == Rule::ParamObjectCandidate)
        .map(|f| f.message.as_str())
        .collect();
    assert_eq!(msgs.len(), 3, "{msgs:?}");
    assert!(
        msgs[0].starts_with("`a` repeats 3+ parameters of `b`"),
        "{msgs:?}"
    );
    assert!(
        msgs[1].starts_with("`b` repeats 3+ parameters of `a`"),
        "{msgs:?}"
    );
    assert!(
        msgs[2].starts_with("`c` repeats 3+ parameters of `a`"),
        "{msgs:?}"
    );
}

// frob:tests crates/grimble-lints/src/neat/effects.rs::effects
#[test]
fn a_long_chain_of_local_calls_still_reaches_the_ambient_call() {
    let n = 20_000;
    let mut src = String::from("// frob:honest\nfn f0() { f1(); }\n");
    src.extend((1..n).map(|i| format!("fn f{i}() {{ f{}(); }}\n", i + 1)));
    src.extend([format!("fn f{n}() {{ let _ = std::env::var(\"X\"); }}\n")]);
    let r = run(&src);
    assert!(fires(&r, Rule::EffectCeilingExceeded), "{:?}", r.claims);
}

// frob:tests crates/grimble-lints/src/neat/shape.rs::param_object_candidates
#[test]
fn many_units_sharing_one_parameter_do_not_make_twins() {
    let mut src = String::new();
    src.extend((0..3_000).map(|i| format!("fn u{i}(shared: u8, own{i}: u8) {{}}\n")));
    let r = run(&src);
    assert!(
        !fires(&r, Rule::ParamObjectCandidate),
        "{} findings",
        r.findings.len()
    );
}
