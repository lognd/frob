//! VMOD021 `no-outage-case` (language-v2.md L18): an item cited for an outage variant whose test
//! reaches a flow `double` that cites no `for outage` case.

// frob:ticket 01MADSSWAK9EBJA8ZYMTM60JEG

use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

/// Bind a repository made of `files`; the model is `design/m.grmb`.
fn bind(files: &[(&str, &str)]) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    let mut model = ModelFiles::new();
    for (rel, text) in files {
        let p = dir.path().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, text).unwrap();
        if std::path::Path::new(rel)
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("grmb"))
        {
            model = model.with_file(rel, text.as_bytes().to_vec());
        }
    }
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
    grimble_bind::bind(&BindInput {
        root: dir.path(),
        entries: &walked.files,
        model: &model,
        modeled: &[],
        strict: false,
        rename_min_tokens: 12,
        ledger_dir: "tickets",
    })
}

/// The `no-outage-case` findings of `b`.
fn hits(b: &Binding) -> Vec<&grimble_bind::BindFinding> {
    b.findings
        .iter()
        .filter(|f| f.rule == "VMOD021" && f.message.starts_with("no-outage-case"))
        .collect()
}

/// A repository whose item is cited for `declined` by `test_declined`, with `double` declared.
fn repo(test_body: &str, double: &str) -> Binding {
    let model = format!(
        "grimble = \"2\";\nmodule m;\n\
system s {{\n  actor customer : human;\n  goal customer {{ attr dimension = action; buy {{ }} }}\n  step system.pay : {{ ok, declined }};\n  scenario sc satisfies customer.buy {{\n    system.pay => {{\n      ok => end ok;\n      declined => end err(declined);\n    }}\n  }}\n}}\n\
impl system.pay for sc {{ handler \"web/run.py::run\"; in node web; chain {{ call c \"web/run.py::run\" {{ Declined => declined; verified_by \"tests/test_pay.py::test_declined\" for system.pay.declined; }} }} }}\n\
node web : trusted {{ kind component; owns \"web/**\"; }}\n\
node api : trusted {{ kind service; owns \"api/**\"; }}\n\
node d : trusted {{ owns \"design/**\"; }}\n\
flow f : web calls api {{ sends Public; }}\n{double}\n"
    );
    bind(&[
        ("design/m.grmb", &model),
        ("api/__init__.py", ""),
        ("api/svc.py", "def put(x):\n    return x\n"),
        ("web/__init__.py", ""),
        ("web/run.py", "def run():\n    return 1\n"),
        ("t/__init__.py", ""),
        ("t/fake.py", "def put(x):\n    return x\n"),
        (
            "t/hooks.py",
            "class A:\n    def go(self):\n        return 1\n\n\nclass B:\n    def go(self):\n        return 2\n",
        ),
        ("tests/test_pay.py", test_body),
    ])
}

const RUNS_ON_FAKE: &str =
    "from t.fake import put\n\n\ndef test_declined():\n    assert put(1) == 1\n";
const NOT_ON_FAKE: &str = "def test_declined():\n    assert 1 == 1\n";
const OPEN_REACH: &str = "from t.fake import put\nfrom t.hooks import A, B\n\n\ndef test_declined(flag):\n    h = A() if flag else B()\n    h.go()\n    assert put(1) == 1\n";
const NO_CASE: &str = "double fake_api { unit \"t/fake.py::put\"; stands_for f; }";
const WITH_CASE: &str = "double fake_api { unit \"t/fake.py::put\"; stands_for f; verified_by \"tests/test_pay.py::test_declined\" for outage; }";

// frob:tests crates/grimble-bind/src/double_outage.rs::evaluate
#[test]
fn an_outage_item_on_a_double_with_no_outage_case_fires() {
    let b = repo(RUNS_ON_FAKE, NO_CASE);
    let h = hits(&b);
    assert_eq!(h.len(), 1, "{:#?}", b.findings);
    assert!(h[0].message.contains("fake_api"), "{}", h[0].message);
}

// frob:tests crates/grimble-bind/src/double_outage.rs::uncovered_doubles
#[test]
fn a_double_with_an_outage_case_is_clean() {
    let b = repo(RUNS_ON_FAKE, WITH_CASE);
    assert!(hits(&b).is_empty(), "{:#?}", b.findings);
}

// frob:tests crates/grimble-bind/src/double_outage.rs::double_run_by
#[test]
fn a_test_that_does_not_reach_the_double_is_quiet() {
    let b = repo(NOT_ON_FAKE, NO_CASE);
    assert!(hits(&b).is_empty(), "{:#?}", b.findings);
}

// frob:tests crates/grimble-bind/src/double_outage.rs::double_run_by
#[test]
fn an_open_reach_is_quiet() {
    let b = repo(OPEN_REACH, NO_CASE);
    assert!(hits(&b).is_empty(), "{:#?}", b.findings);
}
