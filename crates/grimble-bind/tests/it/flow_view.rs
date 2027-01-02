//! The measured view of a flow and the proven dependency claims (flows-v2.md 5.3 and 7, slice F4).

// frob:ticket 01MBB9RKR7KR81HMRX2DM4895V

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

const WEB: &str = "from api.routes import route\n\n\ndef run():\n    return route()\n";

fn model(claims: &str) -> String {
    format!(
        "grimble = \"2\";\nmodule m;\nnode web : trusted {{ kind component; owns \"web/**\"; }}\nnode api : trusted {{ kind component; owns \"api/**\"; }}\nnode d : trusted {{ owns \"design/**\"; }}\nflow f : web calls api {{ only \"api/routes.py::route\", \"api/other.py::internal\"; sends Public; returns Public; }}\nclaim k {{ {claims} }}\n"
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

// frob:tests crates/grimble-bind/src/flow_view.rs::evaluate
#[test]
fn the_view_counts_the_crossing_and_marks_the_unused_operand() {
    let m = model("never web depends on d;");
    let b = bind(&repo(&m, WEB));
    let v = b
        .flow_views
        .get("flow/f")
        .unwrap_or_else(|| panic!("{:?}", b.flow_views.keys()));
    assert_eq!((v.crossing > 0, v.width), (true, 1), "{v:?}");
    assert!(v.sites.iter().any(|s| s.contains("web/run.py")), "{v:?}");
    assert_eq!(v.source, "only");
    let used: Vec<(&str, bool)> = v
        .operands
        .iter()
        .map(|o| (o.text.as_str(), o.used))
        .collect();
    assert!(
        used.contains(&("\"api/routes.py::route\"", true))
            || used.iter().any(|(t, u)| t.contains("route") && *u),
        "{used:?}"
    );
    assert!(
        used.iter().any(|(t, u)| t.contains("internal") && !*u),
        "{used:?}"
    );
    assert!(!v.hidden, "{v:?}");
}

// frob:tests crates/grimble-bind/src/flow_view.rs::evaluate
#[test]
fn only_a_claim_that_reads_the_flow_is_listed() {
    let m = model("never web depends on d;") + "claim j { never api depends on web; }\n";
    let b = bind(&repo(&m, WEB));
    let v = &b.flow_views["flow/f"];
    let texts: Vec<&str> = v.read_by.iter().map(|r| r.text.as_str()).collect();
    assert!(
        texts.iter().any(|t| t.contains("web depends on d")),
        "{texts:?}"
    );
    assert!(
        !texts.iter().any(|t| t.contains("api depends on web")),
        "{texts:?}"
    );
}

// frob:tests crates/grimble-bind/src/dep_claims.rs::evaluate
#[test]
fn a_claim_that_holds_with_every_edge_placed_is_proven() {
    let m = model("never web depends on d;");
    let b = bind(&repo(&m, WEB));
    assert!(
        b.proven_claims.iter().any(|a| a.contains('k')),
        "{:?} {:?}",
        b.proven_claims,
        b.findings
    );
}

// frob:tests crates/grimble-bind/src/dep_claims.rs::evaluate
#[test]
fn a_possible_edge_or_a_refutation_is_never_proven() {
    // an unresolved call in api could end in web: CLAIM003 stands, so the claim is not proven
    let m = model("never api depends on web;");
    let mut files = repo(&m, WEB);
    files.retain(|(p, _)| *p != "api/other.py");
    files.push((
        "api/other.py",
        "def internal(g):\n    f = g()\n    return f()\n",
    ));
    let b = bind(&files);
    assert!(
        b.findings.iter().any(|f| f.rule == "CLAIM003"),
        "{:?}",
        b.findings
    );
    assert!(b.proven_claims.is_empty(), "{:?}", b.proven_claims);
    // a declared path refutes it
    let m = model("never web depends on api;");
    let b = bind(&repo(&m, WEB));
    assert!(b.proven_claims.is_empty(), "{:?}", b.proven_claims);
}

// frob:tests crates/grimble-bind/src/dep_claims.rs::evaluate
#[test]
fn an_only_via_claim_with_no_path_is_vacuous_not_proven() {
    let m = model("api depends on web only via d;");
    let b = bind(&repo(&m, WEB));
    assert!(b.proven_claims.is_empty(), "{:?}", b.proven_claims);
}
