//! `[[evidence.runner]]` parsing and case grouping (evidence-strength.md 4.2).
// frob:ticket 01MB7651J6TPE5RJY4SCH5YVGF
use grimble_bind::runner::{RunnerError, RunnerKind, group, parse_runners};

const TWO: &str = r#"
[[evidence.runner]]
cases = "conformance/parse/**/expect.toml"
unit  = "tests/parse.rs::run_parse"

[[evidence.runner]]
cases    = "conformance/diff/**/expect.toml"
unit     = "tests/diff.rs::agrees"
oracle   = "peg/src/lib.rs::parse"
compares = "syntax/src/lib.rs::parse"
"#;

fn case(p: &str, stub: bool) -> (String, bool) {
    (p.to_owned(), stub)
}

#[test]
fn no_table_means_no_runners() {
    assert_eq!(parse_runners("[vmodel]\n").unwrap(), vec![]);
}

#[test]
fn declarations_parse_with_kinds() {
    let r = parse_runners(TWO).unwrap();
    assert_eq!(r.len(), 2);
    assert_eq!(r[0].kind(), RunnerKind::Test);
    assert_eq!(r[1].kind(), RunnerKind::Differential);
    assert_eq!(r[1].compares.as_deref(), Some("syntax/src/lib.rs::parse"));
}

#[test]
fn an_oracle_without_compares_or_the_reverse_is_refused() {
    let a = "[[evidence.runner]]\ncases=\"a/**\"\nunit=\"t.rs::f\"\noracle=\"o.rs::g\"\n";
    let b = "[[evidence.runner]]\ncases=\"a/**\"\nunit=\"t.rs::f\"\ncompares=\"o.rs::g\"\n";
    assert_eq!(parse_runners(a), Err(RunnerError::Pair { index: 0 }));
    assert_eq!(parse_runners(b), Err(RunnerError::Pair { index: 0 }));
}

#[test]
fn missing_empty_unknown_keys_and_bad_globs_are_refused() {
    let no_unit = "[[evidence.runner]]\ncases=\"a/**\"\n";
    assert_eq!(
        parse_runners(no_unit),
        Err(RunnerError::Key {
            index: 0,
            key: "unit"
        })
    );
    let empty = "[[evidence.runner]]\ncases=\" \"\nunit=\"t.rs::f\"\n";
    assert_eq!(
        parse_runners(empty),
        Err(RunnerError::Key {
            index: 0,
            key: "cases"
        })
    );
    let extra = "[[evidence.runner]]\ncases=\"a\"\nunit=\"t.rs::f\"\nlevel=\"unit\"\n";
    assert!(matches!(
        parse_runners(extra),
        Err(RunnerError::Unknown { index: 0, .. })
    ));
    let glob = "[[evidence.runner]]\ncases=\"a/[\"\nunit=\"t.rs::f\"\n";
    assert!(matches!(
        parse_runners(glob),
        Err(RunnerError::Glob { index: 0, .. })
    ));
    assert!(matches!(
        parse_runners("evidence = { runner = 3 }"),
        Err(RunnerError::Shape(_))
    ));
}

#[test]
fn all_cases_of_one_runner_are_one_item_and_stubs_and_strays_never_count() {
    let r = parse_runners(TWO).unwrap();
    let g = group(
        &r,
        &[
            case("conformance/parse/a/expect.toml", false),
            case("conformance/parse/b/expect.toml", false),
            case("conformance/parse/c/expect.toml", true),
            case("conformance/diff/x/expect.toml", false),
            case("conformance/other/y/expect.toml", false),
        ],
    );
    assert_eq!(g.items.len(), 2);
    assert_eq!(g.items[0].unit, "tests/parse.rs::run_parse");
    assert_eq!(g.items[0].cases.len(), 2);
    assert_eq!(g.items[1].kind, RunnerKind::Differential);
    assert_eq!(g.stubs, vec!["conformance/parse/c/expect.toml"]);
    assert_eq!(g.unselected, vec!["conformance/other/y/expect.toml"]);
}

#[test]
fn a_runner_with_only_stub_cases_gives_no_item_and_the_first_match_wins() {
    let text = "[[evidence.runner]]\ncases=\"c/**\"\nunit=\"t.rs::one\"\n\n[[evidence.runner]]\ncases=\"c/a/**\"\nunit=\"t.rs::two\"\n";
    let r = parse_runners(text).unwrap();
    let g = group(
        &r,
        &[
            case("c/a/expect.toml", false),
            case("c/s/expect.toml", true),
        ],
    );
    assert_eq!(g.items.len(), 1);
    assert_eq!(g.items[0].unit, "t.rs::one");
    assert_eq!(g.stubs.len(), 1);
}
