//! `[[evidence.runner]]` parsing and case grouping (evidence-strength.md 4.2).
// frob:ticket 01MB7651J6TPE5RJY4SCH5YVGF
use grimble_bind::runner::{RunnerError, RunnerKind, group, judge, load, parse_runners};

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
fn an_oracle_without_compares_is_refused() {
    let a = "[[evidence.runner]]\ncases=\"a/**\"\nunit=\"t.rs::f\"\noracle=\"o.rs::g\"\n";
    assert_eq!(parse_runners(a), Err(RunnerError::Pair { index: 0 }));
}

#[test]
fn compares_without_an_oracle_is_refused() {
    let b = "[[evidence.runner]]\ncases=\"a/**\"\nunit=\"t.rs::f\"\ncompares=\"o.rs::g\"\n";
    assert_eq!(parse_runners(b), Err(RunnerError::Pair { index: 0 }));
}

#[test]
fn a_missing_unit_key_is_refused() {
    let no_unit = "[[evidence.runner]]\ncases=\"a/**\"\n";
    assert_eq!(
        parse_runners(no_unit),
        Err(RunnerError::Key {
            index: 0,
            key: "unit"
        })
    );
}

#[test]
fn an_empty_cases_key_is_refused() {
    let empty = "[[evidence.runner]]\ncases=\" \"\nunit=\"t.rs::f\"\n";
    assert_eq!(
        parse_runners(empty),
        Err(RunnerError::Key {
            index: 0,
            key: "cases"
        })
    );
}

#[test]
fn an_unknown_key_is_refused() {
    let extra = "[[evidence.runner]]\ncases=\"a\"\nunit=\"t.rs::f\"\nlevel=\"unit\"\n";
    assert!(matches!(
        parse_runners(extra),
        Err(RunnerError::Unknown { index: 0, .. })
    ));
}

#[test]
fn a_bad_glob_is_refused() {
    let glob = "[[evidence.runner]]\ncases=\"a/[\"\nunit=\"t.rs::f\"\n";
    assert!(matches!(
        parse_runners(glob),
        Err(RunnerError::Glob { index: 0, .. })
    ));
}

#[test]
fn a_runner_table_of_the_wrong_shape_is_refused() {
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

const RUNNER_REAL: &str =
    "[[evidence.runner]]\ncases = \"cases/**/expect.toml\"\nunit = \"tests/run.rs::run_cases\"\n";

// frob:ticket 01MB783XW4BFCTK0GFCN1678V2
// frob:tests crates/grimble-bind/src/runner.rs::judge
#[test]
fn judge_without_runners_counts_any_real_case() {
    let real = [
        case("c/a/expect.toml", false),
        case("c/b/expect.toml", false),
    ];
    let j = judge(None, &real);
    assert!(j.counts() && j.items.is_empty());
    assert!(judge(None, &[]).none);
}

// frob:ticket 01MB783XW4BFCTK0GFCN1678V2
// frob:tests crates/grimble-bind/src/runner.rs::judge
#[test]
fn judge_without_runners_never_counts_a_stub() {
    let mixed = [
        case("c/a/expect.toml", false),
        case("c/s/expect.toml", true),
    ];
    let j = judge(None, &mixed);
    assert!(j.stubbed && !j.counts());
}

// frob:ticket 01MB783XW4BFCTK0GFCN1678V2
// frob:tests crates/grimble-bind/src/runner.rs::judge
#[test]
fn judge_with_runners_gives_one_item_per_runner_and_uncounts_unselected_cases() {
    let r = parse_runners(TWO).unwrap();
    let cases = [
        case("conformance/parse/a/expect.toml", false),
        case("conformance/parse/b/expect.toml", false),
        case("conformance/diff/x/expect.toml", false),
    ];
    let j = judge(Some(&r), &cases);
    assert!(j.counts());
    let units: Vec<_> = j
        .items
        .iter()
        .map(|i| (i.unit.as_str(), i.cases.len()))
        .collect();
    assert_eq!(
        units,
        [
            ("tests/parse.rs::run_parse", 2),
            ("tests/diff.rs::agrees", 1)
        ]
    );
    let loose = [case("conformance/other/y/expect.toml", false)];
    let j = judge(Some(&r), &loose);
    assert!(j.unselected && !j.counts());
    // A declared table with no runner selects nothing: it never widens what counts.
    assert!(!judge(Some(&[]), &cases).counts());
}

// frob:ticket 01MB783XW4BFCTK0GFCN1678V2
// frob:tests crates/grimble-bind/src/runner.rs::load
#[test]
fn load_reads_the_table_and_fails_closed_on_a_refused_one() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(load(dir.path()), None);
    std::fs::write(dir.path().join("grimble.toml"), "[grimble]\n").unwrap();
    assert_eq!(load(dir.path()), None);
    std::fs::write(dir.path().join("grimble.toml"), RUNNER_REAL).unwrap();
    assert_eq!(load(dir.path()).unwrap().len(), 1);
    std::fs::write(
        dir.path().join("grimble.toml"),
        "[[evidence.runner]]\ncases = \"a\"\n",
    )
    .unwrap();
    assert_eq!(load(dir.path()), Some(Vec::new()));
}

/// PLAN005 findings on a scenario citing the case directory `cases/a`, with `grimble.toml` text `toml`.
fn plan005_with(toml: Option<&str>, stub: bool) -> usize {
    let dir = tempfile::tempdir().unwrap();
    let put = |rel: &str, text: &str| {
        let p = dir.path().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    };
    put(
        "cases/a/expect.toml",
        if stub {
            "status = \"stub\"\n"
        } else {
            "op = \"x\"\n"
        },
    );
    if let Some(t) = toml {
        put("grimble.toml", t);
    }
    let src = "grimble = \"2\";\nmodule m;\n\nsystem s {\n  actor customer : human;\n  goal customer { attr dimension = action; buy; }\n  step customer.lands;\n  scenario sc satisfies customer.buy {\n    customer.lands -> end ok;\n    verified_by \"cases/a\";\n  }\n}\n";
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
    let model = grimble_model::ModelFiles::new().with_file("model.grmb", src.as_bytes().to_vec());
    let b = grimble_bind::bind(&grimble_bind::BindInput {
        root: dir.path(),
        entries: &walked.files,
        model: &model,
        modeled: &[],
        strict: false,
        rename_min_tokens: 12,
        ledger_dir: "tickets",
    });
    b.findings
        .iter()
        .filter(|f| f.rule == "PLAN005" && f.anchor.ends_with("scenario/s.sc"))
        .count()
}

// frob:ticket 01MB783XW4BFCTK0GFCN1678V2
// frob:tests crates/grimble-bind/src/evidence.rs::classify
#[test]
fn closure_counts_a_case_only_when_a_declared_runner_selects_it() {
    // No table: a real case counts as before; a stub never does.
    assert_eq!(plan005_with(None, false), 0);
    assert_eq!(plan005_with(None, true), 1);
    // A runner selects it: it counts; the stub still does not.
    assert_eq!(plan005_with(Some(RUNNER_REAL), false), 0);
    assert_eq!(plan005_with(Some(RUNNER_REAL), true), 1);
    // A table whose runner selects other cases leaves this one uncounted.
    let other = "[[evidence.runner]]\ncases = \"other/**\"\nunit = \"tests/run.rs::run_cases\"\n";
    assert_eq!(plan005_with(Some(other), false), 1);
}

// frob:ticket 01MB7AE8EMH8QYGFBM347AVS0A
fn vmod026(toml: Option<&str>) -> Vec<String> {
    let dir = tempfile::tempdir().unwrap();
    let model_text = "grimble = \"2\";\nmodule m;\nnode a : trusted { kind component; owns \"a/**\"; }\nnode d : trusted { owns \"design/**\"; }\n";
    let p = dir.path().join("design/m.grmb");
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(&p, model_text).unwrap();
    if let Some(t) = toml {
        std::fs::write(dir.path().join("grimble.toml"), t).unwrap();
    }
    let model =
        grimble_model::ModelFiles::new().with_file("design/m.grmb", model_text.as_bytes().to_vec());
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
    grimble_bind::bind(&grimble_bind::BindInput {
        root: dir.path(),
        entries: &walked.files,
        model: &model,
        modeled: &[],
        strict: false,
        rename_min_tokens: 12,
        ledger_dir: "tickets",
    })
    .findings
    .into_iter()
    .filter(|f| f.rule == "VMOD026")
    .map(|f| f.message)
    .collect()
}

// frob:tests crates/grimble-bind/src/runner.rs::evaluate
#[test]
fn a_malformed_runner_table_fires_vmod026_with_the_remedy() {
    let got = vmod026(Some("[[evidence.runner]]\ncases = \"a/**\"\n"));
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(
        got[0].contains("`unit` must be a non-empty string"),
        "{got:?}"
    );
    assert!(
        got[0].contains("fix the [[evidence.runner]] table in grimble.toml"),
        "{got:?}"
    );
}

// frob:tests crates/grimble-bind/src/runner.rs::evaluate
#[test]
fn a_valid_or_absent_runner_table_is_clean_under_vmod026() {
    assert!(vmod026(Some(TWO)).is_empty());
    assert!(vmod026(Some("[vmodel]\n")).is_empty());
    assert!(vmod026(None).is_empty());
}
