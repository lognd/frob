//! Count budgets (language-v2.md 8, slice L11): `units_used` over the crossing is CLAIM001 above the bound,
//! a bound above the measure is FLOW008 slack, and an edge the model cannot place is never a pass.

// frob:ticket 01MA5DR08428SVB225X3K8SCFH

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

fn of<'b>(b: &'b Binding, rule: &str) -> Vec<&'b grimble_bind::BindFinding> {
    b.findings.iter().filter(|f| f.rule == rule).collect()
}

const WEB_ONE: &str = "from api.routes import route\n\n\ndef run():\n    return route()\n";
const WEB_TWO: &str = "from api.routes import route\nfrom api.other import internal\n\n\ndef run():\n    return route() + internal()\n";

fn model(claim: &str) -> String {
    format!(
        "grimble = \"2\";\nmodule m;\nnode web : trusted {{ kind component; owns \"web/**\"; }}\nnode api : trusted {{ kind component; owns \"api/**\"; surface \"api/**\"; }}\nnode d : trusted {{ owns \"design/**\"; }}\nflow f : web calls api {{ sends Public; returns Public; }}\nclaim k {{ {claim} }}\n"
    )
}

fn repo<'a>(m: &'a str, web: &'a str) -> Vec<(&'a str, &'a str)> {
    vec![
        ("design/m.grmb", m),
        ("api/__init__.py", ""),
        ("api/routes.py", "def route():\n    return 1\n"),
        ("api/other.py", "def internal():\n    return 1\n"),
        ("web/__init__.py", ""),
        ("web/run.py", web),
    ]
}

// frob:tests crates/grimble-bind/src/budget.rs::judge
#[test]
fn units_used_over_the_bound_is_claim001() {
    let m = model("bound units_used f <= 1;");
    let b = bind(&repo(&m, WEB_TWO));
    let f = of(&b, "CLAIM001");
    assert_eq!(f.len(), 1, "{:?}", b.findings);
    assert!(f[0].message.contains("is 2"), "{}", f[0].message);
    assert!(of(&b, "FLOW008").is_empty());
}

// frob:tests crates/grimble-bind/src/budget.rs::judge
#[test]
fn a_bound_above_the_measure_is_flow008_with_the_tight_form() {
    let m = model("bound units_used f <= 3;");
    let b = bind(&repo(&m, WEB_ONE));
    let f = of(&b, "FLOW008");
    assert_eq!(f.len(), 1, "{:?}", b.findings);
    assert!(f[0].reason.is_none());
    assert!(
        f[0].message.contains("bound units_used f <= 1;"),
        "{}",
        f[0].message
    );
    assert!(of(&b, "CLAIM001").is_empty());
}

// frob:tests crates/grimble-bind/src/budget.rs::judge
#[test]
fn a_tight_bound_is_clean() {
    let m = model("bound units_used f <= 1;");
    let b = bind(&repo(&m, WEB_ONE));
    assert!(of(&b, "FLOW008").is_empty(), "{:?}", of(&b, "FLOW008"));
    assert!(of(&b, "CLAIM001").is_empty());
    assert!(of(&b, "CLAIM003").is_empty());
}

// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
// frob:tests crates/grimble-bind/src/budget.rs::judge
#[test]
fn a_slack_fan_out_bound_is_flow008() {
    let b = bind(&repo(&model("bound fan_out web <= 4;"), WEB_ONE));
    assert_eq!(of(&b, "FLOW008").len(), 1, "{:?}", b.findings);
}

// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
// frob:tests crates/grimble-bind/src/budget.rs::judge
#[test]
fn a_slack_fan_in_bound_is_flow008() {
    let b = bind(&repo(&model("bound fan_in api <= 2;"), WEB_ONE));
    assert_eq!(of(&b, "FLOW008").len(), 1, "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/budget.rs::measure
#[test]
fn a_call_the_model_cannot_place_is_unresolved_never_slack() {
    let m = model("bound units_used f <= 3;");
    let web = "def run(client):\n    return client.internal()\n";
    let mut files = repo(&m, web);
    files[3] = (
        "api/other.py",
        "class Other:\n    def internal(self):\n        return 1\n",
    );
    let b = bind(&files);
    assert!(of(&b, "FLOW008").is_empty(), "{:?}", of(&b, "FLOW008"));
    let f = of(&b, "CLAIM003");
    assert_eq!(f.len(), 1, "{:?}", b.findings);
    assert!(f[0].reason.is_some());
}
