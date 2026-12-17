//! Seams (language-v2.md 8, slice L5): SYS014 outside the allowed surface with the route line, FLOW009
//! for a flow with no seam, FLOW008 for an unused `only` operand, and the fail-closed cases.

// frob:ticket 01MA2PV2Y2V9H62AHATBXQZN6Z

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

const API: &str = "def route():\n    return helper()\n\n\ndef helper():\n    return 1\n";
const OTHER: &str = "def internal():\n    return 1\n";
const WEB_ROUTE: &str = "from api.routes import route\n\n\ndef run():\n    return route()\n";
const WEB_INTERNAL: &str =
    "from api.other import internal\n\n\ndef run():\n    return internal()\n";

fn model(api_extra: &str, flow_extra: &str) -> String {
    format!(
        "grimble = \"2\";\nmodule m;\nnode web : trusted {{ kind component; owns \"web/**\"; }}\nnode api : trusted {{ kind component; owns \"api/**\"; {api_extra}}}\nnode d : trusted {{ owns \"design/**\"; }}\nflow f : web calls api {{ {flow_extra}sends Public; returns Public; }}\n"
    )
}

fn repo<'a>(m: &'a str, web: &'a str) -> Vec<(&'a str, &'a str)> {
    vec![
        ("design/m.grmb", m),
        ("api/__init__.py", ""),
        ("api/routes.py", API),
        ("api/other.py", OTHER),
        ("web/__init__.py", ""),
        ("web/run.py", web),
    ]
}

// frob:tests crates/grimble-bind/src/seam.rs::sys014
#[test]
fn an_edge_outside_the_surface_fires_and_an_edge_inside_is_clean() {
    let m = model("surface \"api/routes.py::*\"; ", "");
    let b = bind(&repo(&m, WEB_INTERNAL));
    let f = of(&b, "SYS014");
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].reason.is_none());
    assert!(f[0].message.contains("api/other.py"), "{}", f[0].message);
    assert!(f[0].message.contains("allows only"), "{}", f[0].message);
    assert!(
        f[0].message.contains("widen (needs review)"),
        "{}",
        f[0].message
    );
    let b = bind(&repo(&m, WEB_ROUTE));
    assert!(of(&b, "SYS014").is_empty(), "{:?}", of(&b, "SYS014"));
    assert!(of(&b, "FLOW009").is_empty());
}

// frob:tests crates/grimble-bind/src/seam.rs::sys014
#[test]
fn only_on_the_flow_is_the_allowed_surface_and_a_surface_is_not_consulted() {
    let m = model("surface \"api/**\"; ", "only \"api/routes.py::*\"; ");
    let b = bind(&repo(&m, WEB_INTERNAL));
    assert_eq!(of(&b, "SYS014").len(), 1, "{:?}", of(&b, "SYS014"));
}

// frob:tests crates/grimble-bind/src/seam.rs::sys014
#[test]
fn the_route_line_names_the_surface_unit_that_reaches_the_target() {
    let m = model("surface \"api/routes.py::route\"; ", "");
    let web = "from api.routes import helper\n\n\ndef run():\n    return helper()\n";
    let b = bind(&repo(&m, web));
    let f = of(&b, "SYS014");
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(
        f[0].message.contains("route   api/routes.py::route"),
        "{}",
        f[0].message
    );
    assert!(f[0].message.contains("1 hop"), "{}", f[0].message);
}

// frob:tests crates/grimble-bind/src/seam.rs::evaluate
#[test]
fn a_flow_with_no_only_and_no_surface_is_flow009_and_never_all_units() {
    let m = model("", "");
    let b = bind(&repo(&m, WEB_INTERNAL));
    let f = of(&b, "FLOW009");
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(f[0].anchor, "flow/f");
    assert!(
        of(&b, "SYS014").is_empty(),
        "no surface means FLOW009, not a second finding"
    );
}

// frob:tests crates/grimble-bind/src/seam.rs::flow008
#[test]
fn an_unused_only_operand_is_slack_and_the_tight_form_is_printed() {
    let m = model("", "only \"api/routes.py::*\", \"api/other.py::*\"; ");
    let b = bind(&repo(&m, WEB_ROUTE));
    let f = of(&b, "FLOW008");
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].message.contains("api/other.py"), "{}", f[0].message);
    assert!(
        f[0].message
            .contains("tight form: only \"api/routes.py::*\""),
        "{}",
        f[0].message
    );
}

// frob:tests crates/grimble-bind/src/seam.rs::flow008
#[test]
fn the_tight_form_has_no_slack_and_no_crossing() {
    let tight = model("", "only \"api/routes.py::*\"; ");
    let b = bind(&repo(&tight, WEB_ROUTE));
    assert!(of(&b, "FLOW008").is_empty());
    assert!(of(&b, "SYS014").is_empty());
}

// frob:tests crates/grimble-bind/src/seam.rs::flow008
#[test]
fn a_node_surface_is_exempt_from_slack() {
    let m = model("surface \"api/**\"; ", "");
    let b = bind(&repo(&m, WEB_ROUTE));
    assert!(of(&b, "FLOW008").is_empty());
}

// frob:tests crates/grimble-bind/src/seam.rs::sys014
#[test]
fn a_call_the_model_cannot_place_is_never_a_pass() {
    let m = model(
        "surface \"api/routes.py::*\"; ",
        "only \"api/routes.py::*\"; ",
    );
    let web = "def run(client):\n    return client.internal()\n";
    let mut files = repo(&m, web);
    files[3] = (
        "api/other.py",
        "class Other:\n    def internal(self):\n        return 1\n",
    );
    let b = bind(&files);
    let unresolved: Vec<_> = b
        .findings
        .iter()
        .filter(|f| f.reason.is_some() && f.rule != "FLOW006")
        .collect();
    assert!(!unresolved.is_empty(), "{:?}", b.findings);
    assert!(
        of(&b, "FLOW008").iter().all(|f| f.reason.is_some()),
        "{:?}",
        of(&b, "FLOW008")
    );
}
