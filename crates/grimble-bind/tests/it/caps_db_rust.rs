//! The Rust database driver detectors (ticket 01MAF11QNSVPH1BWNP8C0QB33H): rusqlite, postgres,
//! `tokio_postgres`, mysql and diesel connection methods and `sqlx::query` / `diesel::sql_query` are
//! `db.*` uses refined by their literal SQL; a method of another type, strings and comments are not.

// frob:ticket 01MAF11QNSVPH1BWNP8C0QB33H

use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

/// Binds one Rust file holding `src`, owned by node `a` with `grants`.
fn bind(src: &str, grants: &str) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("src")).unwrap();
    std::fs::create_dir_all(dir.path().join("design")).unwrap();
    std::fs::write(dir.path().join("src").join("a.rs"), src).unwrap();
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

const ALL: &str = "may db.query because=\"x\"; may db.exec because=\"x\"; may db.ddl because=\"x\"; may db.admin because=\"x\";";

/// A function body `body` after the `imports`.
fn rs(imports: &str, params: &str, body: &str) -> String {
    format!("{imports}\n\npub fn go({params}) {{\n    {body}\n}}\n")
}

// frob:tests crates/grimble-bind/src/caps/db_rust.rs::method_calls
#[test]
fn driver_connection_methods_are_db_uses_by_their_sql() {
    let cases = [
        (
            rs(
                "use rusqlite::Connection;",
                "conn: &Connection",
                "conn.execute(\"DELETE FROM users WHERE id = ?1\", [1]).unwrap();",
            ),
            "db.exec",
        ),
        (
            rs(
                "use rusqlite::Connection;",
                "conn: &Connection",
                "let _ = conn.prepare(\"SELECT * FROM users\");",
            ),
            "db.query",
        ),
        (
            rs(
                "use postgres::Client;",
                "c: &mut Client",
                "c.batch_execute(\"CREATE TABLE t (id INT)\").unwrap();",
            ),
            "db.ddl",
        ),
        (
            rs(
                "use tokio_postgres::Client;",
                "c: &Client",
                "let _ = c.query(\"SELECT * FROM users\", &[]);",
            ),
            "db.query",
        ),
        (
            rs(
                "use mysql::{Conn, prelude::Queryable};",
                "c: &mut Conn",
                "c.query_drop(\"UPDATE users SET a = 1\").unwrap();",
            ),
            "db.exec",
        ),
        (
            rs(
                "use diesel::pg::PgConnection;\nuse diesel::connection::SimpleConnection;",
                "c: &mut PgConnection",
                "c.batch_execute(\"GRANT ALL ON users TO bob\").unwrap();",
            ),
            "db.admin",
        ),
    ];
    for (src, atom) in cases {
        let m = cap001(&bind(&src, ""));
        assert!(names(&m, atom), "{src} -> {atom}: {m:?}");
        assert!(cap001(&bind(&src, ALL)).is_empty(), "{src}: granted");
        let narrower = ALL.replace(&format!("may {atom} because=\"x\";"), "");
        assert!(
            names(&cap001(&bind(&src, &narrower)), atom),
            "{src}: a grant without {atom} still fires"
        );
    }
}

// frob:tests crates/grimble-bind/src/caps/db_rust.rs::path_calls
#[test]
fn sqlx_query_and_diesel_sql_query_are_db_uses_by_their_sql() {
    let cases = [
        (
            rs(
                "use sqlx::PgPool;",
                "pool: &PgPool",
                "let _ = sqlx::query(\"SELECT * FROM users\").fetch_all(pool);",
            ),
            "db.query",
        ),
        (
            rs(
                "use sqlx::{PgPool, query_as};",
                "pool: &PgPool",
                "let _ = query_as::<_, (i32,)>(\"DROP TABLE users\").execute(pool);",
            ),
            "db.ddl",
        ),
        (
            rs(
                "use diesel::sql_query;",
                "",
                "let _ = sql_query(\"INSERT INTO users (id) VALUES (1)\");",
            ),
            "db.exec",
        ),
    ];
    for (src, atom) in cases {
        let m = cap001(&bind(&src, ""));
        assert!(names(&m, atom), "{src} -> {atom}: {m:?}");
        assert!(cap001(&bind(&src, ALL)).is_empty(), "{src}: granted");
    }
}

// frob:tests crates/grimble-bind/src/caps/db.rs::refined
#[test]
fn rust_sql_the_analysis_cannot_read_fails_closed() {
    let built = rs(
        "use rusqlite::Connection;",
        "conn: &Connection, t: &str",
        "let q = format!(\"SELECT * FROM {t}\");\n    conn.execute(&q, []).unwrap();",
    );
    let m = cap001(&bind(&built, ALL));
    assert!(
        m.iter()
            .any(|x| x.contains("unbounded-effect/opaque-value")),
        "{m:?}"
    );
}

// frob:ticket 01MAG0S0H30MC18TT4WKSC7SVQ
// frob:tests crates/grimble-bind/src/caps/db.rs::refined
#[test]
fn rust_sql_with_two_statements_fails_closed() {
    let two = rs(
        "use rusqlite::Connection;",
        "conn: &Connection",
        "conn.execute(\"SELECT 1; DROP TABLE users\", []).unwrap();",
    );
    let m = cap001(&bind(&two, ALL));
    assert!(m.iter().any(|x| x.contains("2 statements")), "{m:?}");
}

// frob:tests crates/grimble-bind/src/caps/db_rust.rs::scan_file
#[test]
fn a_local_execute_strings_and_comments_are_not_db_uses() {
    let local = "struct Runner;\n\nimpl Runner {\n    fn execute(&self, _sql: &str) {}\n}\n\npub fn go(r: &Runner) {\n    r.execute(\"DELETE FROM users\");\n    execute(\"DROP TABLE users\");\n}\n\nfn execute(_sql: &str) {}\n";
    let text = "use rusqlite::Connection;\n\n// conn.execute(\"DROP TABLE users\", []);\npub fn go() -> &'static str {\n    let _ = std::any::type_name::<Connection>();\n    \"sqlx::query(\\\"DELETE FROM users\\\"); conn.execute(\\\"DROP TABLE t\\\", [])\"\n}\n";
    let open_only = rs(
        "use rusqlite::Connection;",
        "",
        "let _conn = Connection::open_in_memory().unwrap();",
    );
    for src in [local.to_owned(), text.to_owned(), open_only] {
        let m = cap001(&bind(&src, ""));
        assert!(
            !m.iter().any(|x| x.contains("`db")),
            "{src}: no db use expected: {m:?}"
        );
    }
}
