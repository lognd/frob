//! Wire contracts and `ships with` (language-v2.md slice L13): FLOW014 wire-uncontracted, FLOW016
//! ships-unbacked, FLOW008 reason `ships`, and the merged outage unit.

// frob:ticket 01MA781YQY7G2FHJ3T72VK0NDP

use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

/// Bind a repository whose only model file is `design/m.grmb`.
fn bind(model_text: &str) -> Binding {
    bind_with(model_text, &[])
}

/// Like `bind`, with extra repository files.
fn bind_with(model_text: &str, extra: &[(&str, &str)]) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    for (rel, text) in [
        ("design/m.grmb", model_text),
        ("a/lib.rs", "pub fn a() {}\n"),
        ("b/lib.rs", "pub fn b() {}\n"),
    ]
    .into_iter()
    .chain(extra.iter().copied())
    {
        let p = dir.path().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, text).unwrap();
    }
    let model = ModelFiles::new().with_file("design/m.grmb", model_text.as_bytes().to_vec());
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

/// A model with nodes `a`, `b` (components), `db` (`kind`), and `extra` declarations.
fn model(db_kind: &str, a_extra: &str, extra: &str) -> String {
    format!(
        "grimble = \"2\";\nmodule m;\nnode a : trusted {{ kind component; owns \"a/**\"; {a_extra} }}\nnode b : trusted {{ kind component; owns \"b/**\"; }}\nnode db : trusted {{ kind {db_kind}; }}\nnode d : trusted {{ owns \"design/**\"; }}\n{extra}\n"
    )
}

fn contract(compat: &str) -> String {
    format!(
        "contract c {{ shape \"a/lib.rs::a\"; versioning(scheme=semver, current=\"1.0.0\", compat={compat}); }}\n"
    )
}

// frob:tests crates/grimble-bind/src/wire.rs::uncontracted
#[test]
fn a_wire_direction_without_a_contract_is_no_contract() {
    let b = bind(&model("store", "", "flow f : a writes db { sends Row; }"));
    let f = of(&b, "FLOW014");
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].message.starts_with("no-contract"), "{}", f[0].message);
    assert!(f[0].message.contains("grimble explain FLOW014"));
}

// frob:tests crates/grimble-bind/src/wire.rs::uncontracted
#[test]
fn a_contract_without_compat_is_no_compat() {
    let m = model(
        "store",
        "",
        &format!(
            "flow f : a writes db {{ sends Row contract c; }}\n{}",
            "contract c { shape \"a/lib.rs::a\"; }"
        ),
    );
    let binding = bind(&m);
    let f = of(&binding, "FLOW014")
        .into_iter()
        .map(|f| f.message.clone())
        .collect::<Vec<_>>();
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].starts_with("no-compat"), "{}", f[0]);
}

// frob:tests crates/grimble-bind/src/wire.rs::uncontracted
#[test]
fn a_persisted_flow_needs_backward_compat() {
    let flow = "flow f : a writes db { sends Row contract c; }\n";
    let fwd = bind(&model(
        "store",
        "",
        &format!("{flow}{}", contract("forward")),
    ));
    let f = of(&fwd, "FLOW014");
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].message.starts_with("persisted-needs-backward"));
    for ok in ["backward", "full"] {
        let b = bind(&model("store", "", &format!("{flow}{}", contract(ok))));
        assert!(of(&b, "FLOW014").is_empty(), "{ok}");
    }
}

// frob:tests crates/grimble-bind/src/wire.rs::uncontracted
#[test]
fn forward_only_is_enough_for_a_wire_that_is_not_persisted() {
    let m = model(
        "external",
        "",
        &format!(
            "flow f : a calls db {{ sends Req contract c; }}\n{}",
            contract("forward")
        ),
    );
    assert!(of(&bind(&m), "FLOW014").is_empty());
}

// frob:tests crates/grimble-bind/src/wire.rs::uncontracted
#[test]
fn ships_with_exempts_a_wire_that_is_not_persisted_but_never_a_persisted_one() {
    let external = model(
        "external",
        "ships with db;",
        "flow f : a calls db { sends Req; }",
    );
    assert!(of(&bind(&external), "FLOW014").is_empty());
    let store = model(
        "store",
        "ships with db;",
        "flow f : a writes db { sends Row; }",
    );
    assert_eq!(of(&bind(&store), "FLOW014").len(), 1);
}

// frob:tests crates/grimble-bind/src/wire.rs::uncontracted
#[test]
fn a_flow_between_nodes_that_own_code_is_not_judged() {
    let m = model("store", "", "flow f : a calls b { sends Row; }");
    assert!(of(&bind(&m), "FLOW014").is_empty());
}

// frob:tests crates/grimble-bind/src/wire.rs::unbacked
#[test]
fn ships_with_is_unresolved_and_required_until_config_shows_it() {
    let m = model(
        "store",
        "ships with b;",
        "flow f : a calls b { sends Row; }",
    );
    let binding = bind(&m);
    let f = of(&binding, "FLOW016");
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].required, "an unbacked ships with gates the run");
    assert!(f[0].message.contains("config-opaque"));
}

// frob:tests crates/grimble-bind/src/wire.rs::pointless
#[test]
fn a_ships_with_no_flow_joins_is_slack() {
    let m = model("store", "ships with b;", "");
    let binding = bind(&m);
    let f = of(&binding, "FLOW008");
    assert!(f.iter().any(|f| f.message.contains("(ships)")), "{f:?}");
}

// frob:tests crates/grimble-bind/src/wire.rs::pointless
#[test]
fn a_ships_with_over_a_flow_that_is_not_decided_wire_is_never_slack() {
    let m = model(
        "store",
        "ships with b;",
        "flow f : a calls b { sends Row; }",
    );
    let binding = bind(&m);
    let f = of(&binding, "FLOW008");
    let ships: Vec<_> = f.iter().filter(|f| f.message.contains("(ships)")).collect();
    assert_eq!(ships.len(), 1, "{f:?}");
    assert!(ships[0].reason.is_some(), "unresolved, not an error");
}

// frob:tests crates/grimble-bind/src/wire.rs::pointless
#[test]
fn a_ships_with_over_a_decided_wire_is_not_slack() {
    let m = model(
        "store",
        "ships with db;",
        &format!(
            "flow f : a writes db {{ sends Row contract c; }}\n{}",
            contract("backward")
        ),
    );
    let b = bind(&m);
    assert!(
        of(&b, "FLOW008")
            .iter()
            .all(|f| !f.message.contains("(ships)")),
        "{:?}",
        of(&b, "FLOW008")
    );
}

// frob:ticket 01MADV44YGJ67HMJPW5BDTXQTQ
// frob:tests crates/grimble-bind/src/wire.rs::shared_image
#[test]
fn one_dockerfile_both_nodes_select_backs_ships_with() {
    let m = "grimble = \"2\";\nmodule m;\nnode a : trusted { kind component; owns \"a/**\"; ships with b; config \"infra/Dockerfile\"; }\nnode b : trusted { kind component; owns \"b/**\"; config \"infra/Dockerfile\"; }\nnode d : trusted { owns \"design/**\"; }\n";
    let binding = bind_with(m, &[("infra/Dockerfile", "FROM scratch\n")]);
    assert!(
        of(&binding, "FLOW016").is_empty(),
        "{:?}",
        of(&binding, "FLOW016")
    );
}

// frob:ticket 01MADV44YGJ67HMJPW5BDTXQTQ
// frob:tests crates/grimble-bind/src/wire.rs::shared_image
#[test]
fn different_dockerfiles_leave_ships_with_unresolved() {
    let two = "grimble = \"2\";\nmodule m;\nnode a : trusted { kind component; owns \"a/**\"; ships with b; config \"infra/a.Dockerfile\"; }\nnode b : trusted { kind component; owns \"b/**\"; config \"infra/b.Dockerfile\"; }\nnode d : trusted { owns \"design/**\"; }\n";
    let files = [
        ("infra/a.Dockerfile", "FROM scratch\n"),
        ("infra/b.Dockerfile", "FROM scratch\n"),
    ];
    assert_eq!(of(&bind_with(two, &files), "FLOW016").len(), 1);
}

// frob:ticket 01MADV44YGJ67HMJPW5BDTXQTQ
// frob:tests crates/grimble-bind/src/wire.rs::shared_image
#[test]
fn a_dockerfile_on_one_side_only_leaves_ships_with_unresolved() {
    let one = "grimble = \"2\";\nmodule m;\nnode a : trusted { kind component; owns \"a/**\"; ships with b; config \"infra/Dockerfile\"; }\nnode b : trusted { kind component; owns \"b/**\"; }\nnode d : trusted { owns \"design/**\"; }\n";
    assert_eq!(
        of(&bind_with(one, &[("infra/Dockerfile", "x\n")]), "FLOW016").len(),
        1
    );
}
