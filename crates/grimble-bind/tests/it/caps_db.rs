//! The `db` sub-atoms on Python DB-API calls (ticket 01MA0FFQ79GJC9FJAJ70WDE5MW): a literal SQL
//! string passed to `execute` on a driver connection is a `db.query`, `db.exec`, `db.ddl` or
//! `db.admin` use; `may db` covers every child, `may db.query` covers no `db.admin`, and SQL the
//! analysis cannot read is an opaque-value finding naming why.

// frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW

use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

fn bind(src: &str, grants: &str) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("src")).unwrap();
    std::fs::create_dir_all(dir.path().join("design")).unwrap();
    std::fs::write(dir.path().join("src/a.py"), src).unwrap();
    let model = format!(
        "grimble = \"2\";\nmodule m;\nnode a : trusted {{\n  owns \"src/**\";\n  {grants}\n}}\n"
    );
    std::fs::write(dir.path().join("design/model.grmb"), &model).unwrap();
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
    let mf = ModelFiles::new().with_file("design/model.grmb", model.into_bytes());
    grimble_bind::bind(&BindInput {
        root: dir.path(),
        entries: &walked.files,
        model: &mf,
        modeled: &[],
        strict: false,
        rename_min_tokens: 12,
        ledger_dir: "tickets",
    })
}

/// The CAP001 messages.
fn cap001(b: &Binding) -> Vec<String> {
    b.findings
        .iter()
        .filter(|f| f.rule == "CAP001")
        .map(|f| f.message.clone())
        .collect()
}

fn names(m: &[String], atom: &str) -> bool {
    m.iter().any(|x| x.contains(&format!("`{atom}`")))
}

fn script(sql: &str) -> String {
    format!(
        "import sqlite3\n\ndef go():\n    conn = sqlite3.connect('x.db')\n    conn.execute({sql})\n"
    )
}

// frob:tests crates/grimble-bind/src/caps/db.rs::refined
#[test]
fn each_literal_operation_is_its_own_sub_atom() {
    for (sql, atom) in [
        ("\"SELECT * FROM users WHERE id = ?\"", "db.query"),
        ("\"INSERT INTO users (name) VALUES (?)\"", "db.exec"),
        ("\"CREATE TABLE users (id INTEGER)\"", "db.ddl"),
        ("\"ATTACH DATABASE 'o.db' AS o\"", "db.admin"),
        ("\"SELECT load_extension('evil')\"", "db.admin"),
    ] {
        let m = cap001(&bind(&script(sql), ""));
        assert!(names(&m, atom), "{sql} -> {atom}: {m:?}");
        for other in ["db.query", "db.exec", "db.ddl", "db.admin"] {
            if other != atom && !(atom == "db.admin" && other == "db.query") {
                assert!(!names(&m, other), "{sql} is not {other}: {m:?}");
            }
        }
    }
}

// frob:tests crates/grimble-bind/src/caps.rs::covers
#[test]
fn the_parent_grant_covers_every_child_and_a_child_grant_only_itself() {
    let select = script("\"SELECT * FROM users\"");
    let attach = script("\"ATTACH DATABASE 'o.db' AS o\"");
    assert!(cap001(&bind(&select, "may db because=\"x\";")).is_empty());
    assert!(cap001(&bind(&attach, "may db because=\"x\";")).is_empty());
    assert!(cap001(&bind(&select, "may db.query because=\"x\";")).is_empty());
    let m = cap001(&bind(&attach, "may db.query because=\"x\";"));
    assert!(
        names(&m, "db.admin"),
        "a query grant must not cover admin: {m:?}"
    );
    assert!(cap001(&bind(&attach, "may db.admin because=\"x\";")).is_empty());
}

// frob:tests crates/grimble-bind/src/caps/db.rs::literal_sql
#[test]
fn sql_the_analysis_cannot_read_fails_closed_naming_why() {
    for (sql, why) in [
        ("q", "not a literal"),
        ("f\"SELECT * FROM {t}\"", "built at run time"),
        ("\"SELECT 1; DROP TABLE users\"", "2 statements"),
        ("\"SELEKT nonsense\"", "does not parse"),
    ] {
        let m = cap001(&bind(&script(sql), "may db because=\"x\";"));
        assert!(
            m.iter()
                .any(|x| x.contains("unbounded-effect/opaque-value") && x.contains(why)),
            "{sql}: {m:?}"
        );
    }
}
