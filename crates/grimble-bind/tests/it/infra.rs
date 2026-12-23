//! GUAR005 `infra-graph-mismatch` (language-v2.md L19): SQL GRANT rows against the flows.

// frob:ticket 01MAD0CKDCFCNVZ7PWS0TD864E

use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

/// Bind a repository made of `files`.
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

/// A model with `app`, `other` and `db` (trust `db_trust`), plus `flows`; `sql` is db's grants.
fn repo(db_trust: &str, flows: &str, sql: &str) -> Binding {
    let model = format!(
        "grimble = \"2\";\nmodule m;\nnode app : trusted {{ kind component; owns \"app/**\"; }}\nnode other : trusted {{ kind component; owns \"other/**\"; }}\nnode db : {db_trust} {{ kind component; owns \"db/**\"; config \"db/grants.sql\"; }}\nnode d : trusted {{ owns \"design/**\"; }}\n{flows}\n"
    );
    bind(&[("design/m.grmb", &model), ("db/grants.sql", sql)])
}

/// The messages of the GUAR005 findings; `resolved` picks fired or Unresolved ones.
fn messages(b: &Binding, resolved: bool) -> Vec<String> {
    b.findings
        .iter()
        .filter(|f| f.rule == "GUAR005" && f.reason.is_none() == resolved)
        .map(|f| f.message.clone())
        .collect()
}

#[test]
fn permits_undeclared_fires_without_a_flow() {
    let b = repo("trusted", "", "GRANT SELECT ON t TO app;");
    let m = messages(&b, true);
    assert_eq!(m.len(), 1, "{m:?}");
    assert!(m[0].starts_with("permits-undeclared"), "{m:?}");
}

#[test]
fn a_matching_flow_and_row_is_clean() {
    let b = repo(
        "trusted",
        "flow f : app reads db { }",
        "GRANT SELECT ON t TO app;",
    );
    assert!(messages(&b, true).is_empty());
    assert!(messages(&b, false).is_empty());
}

#[test]
fn verb_wider_fires_when_the_row_writes_and_the_flow_reads() {
    let b = repo(
        "trusted",
        "flow f : app reads db { }",
        "GRANT INSERT, SELECT ON t TO app;",
    );
    let m = messages(&b, true);
    assert_eq!(m.len(), 1, "{m:?}");
    assert!(m[0].starts_with("verb-wider"), "{m:?}");
}

#[test]
fn reverse_verb_wider_fires_when_a_writes_flow_has_only_read_rows() {
    let b = repo(
        "trusted",
        "flow f : app writes db { }",
        "GRANT SELECT ON t TO app;",
    );
    let m = messages(&b, true);
    assert_eq!(m.len(), 1, "{m:?}");
    assert!(m[0].starts_with("verb-wider"), "{m:?}");
}

#[test]
fn a_writes_flow_with_a_write_row_among_read_rows_is_clean() {
    let b = repo(
        "trusted",
        "flow f : app writes db { }",
        "GRANT SELECT ON t TO app;\nGRANT INSERT ON t TO app;",
    );
    assert!(messages(&b, true).is_empty());
    assert!(messages(&b, false).is_empty());
}

#[test]
fn reverse_verb_wider_is_silent_when_a_row_is_undecided() {
    let b = repo(
        "trusted",
        "flow f : app writes db { }",
        "GRANT SELECT ON t TO app;\nGRANT INSERT ON t TO ${who};",
    );
    assert!(messages(&b, true).is_empty(), "{:?}", messages(&b, true));
    assert!(!messages(&b, false).is_empty());
}

#[test]
fn a_writes_flow_covers_a_write_row() {
    let b = repo(
        "trusted",
        "flow f : app writes db { }",
        "GRANT ALL ON t TO app;",
    );
    assert!(messages(&b, true).is_empty());
}

#[test]
fn wildcard_fires_above_foreign_and_not_at_foreign() {
    let above = repo("trusted", "", "GRANT SELECT ON t TO PUBLIC;");
    assert!(
        messages(&above, true)
            .iter()
            .any(|m| m.starts_with("wildcard"))
    );
    let foreign = repo("foreign", "", "GRANT SELECT ON t TO PUBLIC;");
    assert!(messages(&foreign, true).is_empty());
}

#[test]
fn denies_declared_fires_for_a_flow_no_row_permits() {
    let b = repo(
        "trusted",
        "flow f : app calls db { }\nflow g : other calls db { }",
        "GRANT SELECT ON t TO other;",
    );
    let m = messages(&b, true);
    assert_eq!(m.len(), 1, "{m:?}");
    assert!(m[0].starts_with("denies-declared"), "{m:?}");
}

#[test]
fn a_template_is_a_required_unresolved_and_blocks_denies() {
    let b = repo(
        "trusted",
        "flow f : app calls db { }",
        "GRANT SELECT ON t TO ${ROLE};",
    );
    assert!(messages(&b, true).is_empty());
    let found: Vec<_> = b
        .findings
        .iter()
        .filter(|f| f.rule == "GUAR005" && f.reason.is_some())
        .collect();
    assert_eq!(found.len(), 1);
    assert!(found[0].required);
}

#[test]
fn a_role_naming_no_node_is_unresolved() {
    let b = repo("trusted", "", "GRANT SELECT ON t TO stranger;");
    let m = messages(&b, false);
    assert_eq!(m.len(), 1, "{m:?}");
    assert!(m[0].starts_with("config-opaque"));
}

#[test]
fn a_config_that_is_not_sql_is_unresolved() {
    let model = "grimble = \"2\";\nmodule m;\nnode db : trusted { kind component; owns \"db/**\"; config \"db/policy.yaml\"; }\nnode d : trusted { owns \"design/**\"; }\n";
    let b = bind(&[
        ("design/m.grmb", model),
        ("db/policy.yaml", "kind: NetworkPolicy\n"),
    ]);
    assert_eq!(messages(&b, false).len(), 1);
    assert!(messages(&b, true).is_empty());
}

#[test]
fn a_config_selecting_no_file_is_unresolved() {
    let model = "grimble = \"2\";\nmodule m;\nnode db : trusted { kind component; owns \"db/**\"; config \"db/none.sql\"; }\nnode d : trusted { owns \"design/**\"; }\n";
    let b = bind(&[("design/m.grmb", model)]);
    assert_eq!(messages(&b, false).len(), 1);
}

#[test]
fn adding_an_allow_row_never_removes_a_finding() {
    let base = repo("trusted", "", "GRANT SELECT ON t TO app;");
    let more = repo(
        "trusted",
        "",
        "GRANT SELECT ON t TO app;\nGRANT SELECT ON u TO other;",
    );
    assert!(messages(&more, true).len() >= messages(&base, true).len());
}

#[test]
fn no_config_clause_means_not_applicable() {
    let model = "grimble = \"2\";\nmodule m;\nnode d : trusted { owns \"design/**\"; }\n";
    let b = bind(&[("design/m.grmb", model)]);
    assert!(b.findings.iter().all(|f| f.rule != "GUAR005"));
}
