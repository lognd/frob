//! The `table` and `engine` slots of the `db` grants and the Go, TypeScript/JavaScript and Java
//! driver detectors (ticket 01MA1314Z8KXX4PBHG5NJSE7JV): a literal SQL string is one use per
//! operation and table, a table-scoped grant clears only the tables it names, and SQL or tables the
//! analysis cannot read fail closed.

// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV

use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

/// Binds one source file `name` holding `src`, owned by node `a` with `grants`.
fn bind(name: &str, src: &str, grants: &str) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("src")).unwrap();
    std::fs::create_dir_all(dir.path().join("design")).unwrap();
    std::fs::write(dir.path().join("src").join(name), src).unwrap();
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

fn opaque(m: &[String], why: &str) -> bool {
    m.iter()
        .any(|x| x.contains("unbounded-effect/opaque-value") && x.contains(why))
}

const ALL: &str = "may db.query because=\"x\"; may db.exec because=\"x\"; may db.ddl because=\"x\"; may db.admin because=\"x\";";

fn py(sql: &str) -> String {
    format!(
        "import sqlite3\n\ndef go():\n    conn = sqlite3.connect('x.db')\n    conn.execute({sql})\n"
    )
}

fn go_src(call: &str) -> String {
    format!(
        "package m\n\nimport \"database/sql\"\n\nfunc F(db *sql.DB, q string) {{\n\t{call}\n}}\n"
    )
}

fn pg(call: &str) -> String {
    format!(
        "import {{ Pool }} from 'pg';\nconst pool = new Pool();\nexport function f(q) {{ {call}; }}\n"
    )
}

fn java(call: &str) -> String {
    format!(
        "import java.sql.Connection;\nimport java.sql.Statement;\nclass A {{\n  void f(Connection conn, String q) throws Exception {{\n    Statement st = conn.createStatement();\n    {call};\n  }}\n}}\n"
    )
}

// frob:tests crates/grimble-bind/src/caps/db.rs::op_uses
#[test]
fn a_table_grant_clears_only_the_tables_it_names() {
    let select = py("\"SELECT * FROM users WHERE id = ?\"");
    let grant = |t: &str| format!("may db.query(table=\"{t}\") because=\"x\";");
    assert!(cap001(&bind("a.py", &select, &grant("users"))).is_empty());
    assert!(cap001(&bind("a.py", &select, &grant("*"))).is_empty());
    let m = cap001(&bind("a.py", &select, &grant("orders")));
    assert!(
        m.iter()
            .any(|x| x.contains("`db.query`") && x.contains("table=\"users\"")),
        "{m:?}"
    );
    let join = py("\"SELECT * FROM users JOIN orders ON users.id = orders.uid\"");
    let both = "may db.query(table=\"users\", table=\"orders\") because=\"x\";";
    assert!(cap001(&bind("a.py", &join, both)).is_empty());
    assert!(!cap001(&bind("a.py", &join, &grant("users"))).is_empty());
}

// frob:tests crates/grimble-bind/src/caps/db.rs::op_uses
#[test]
fn reads_and_writes_are_judged_by_their_own_operation() {
    let copy = py("\"INSERT INTO archive SELECT * FROM users\"");
    let ok = "may db.exec(table=\"archive\") because=\"x\"; may db.query(table=\"users\") because=\"x\";";
    assert!(cap001(&bind("a.py", &copy, ok)).is_empty());
    let swapped = "may db.exec(table=\"users\") because=\"x\"; may db.query(table=\"archive\") because=\"x\";";
    let m = cap001(&bind("a.py", &copy, swapped));
    assert!(names(&m, "db.exec") && names(&m, "db.query"), "{m:?}");
}

// frob:tests crates/grimble-bind/src/caps/db.rs::op_uses
#[test]
fn the_engine_slot_matches_the_driver_dialect() {
    let select = py("\"SELECT * FROM users\"");
    let sqlite = "may db.query(table=\"users\", engine=\"sqlite\") because=\"x\";";
    let postgres = "may db.query(table=\"users\", engine=\"postgres\") because=\"x\";";
    assert!(cap001(&bind("a.py", &select, sqlite)).is_empty());
    assert!(names(&cap001(&bind("a.py", &select, postgres)), "db.query"));
    // database/sql serves every engine: only a grant for every engine decides it
    let g = go_src("db.Query(\"SELECT * FROM users\")");
    let m = cap001(&bind("a.go", &g, postgres));
    assert!(opaque(&m, "cannot be resolved statically"), "{m:?}");
    assert!(
        cap001(&bind(
            "a.go",
            &g,
            "may db.query(table=\"users\") because=\"x\";"
        ))
        .is_empty()
    );
}

// frob:tests crates/grimble-bind/src/caps/db.rs::op_uses
#[test]
fn tables_the_text_does_not_fix_fail_closed_under_a_table_grant() {
    let grant = "may db.query(table=\"users\") because=\"x\";";
    for sql in [
        "\"WITH u AS (SELECT * FROM users) SELECT * FROM u\"",
        "\"SELECT * FROM generate_series(1, 3)\"",
    ] {
        let m = cap001(&bind("a.py", &py(sql), grant));
        assert!(opaque(&m, "tables unknown"), "{sql}: {m:?}");
        // a grant with no table still covers it
        assert!(
            cap001(&bind("a.py", &py(sql), "may db.query because=\"x\";")).is_empty(),
            "{sql}"
        );
    }
    // a statement that names no table needs every table
    let m = cap001(&bind("a.py", &py("\"SELECT 1\""), grant));
    assert!(names(&m, "db.query"), "{m:?}");
}

// frob:tests crates/grimble-bind/src/caps/db.rs::scan_drivers
#[test]
fn go_database_sql_and_pgx_calls_are_db_uses() {
    for (call, atom) in [
        (
            "db.Query(\"SELECT * FROM users WHERE id = $1\", 1)",
            "db.query",
        ),
        ("db.ExecContext(nil, \"DELETE FROM users\")", "db.exec"),
        ("db.QueryRow(\"SELECT 1\")", "db.query"),
        ("db.Prepare(\"CREATE TABLE t (id INT)\")", "db.ddl"),
    ] {
        let m = cap001(&bind("a.go", &go_src(call), ""));
        assert!(names(&m, atom), "{call} -> {atom}: {m:?}");
        assert!(
            cap001(&bind("a.go", &go_src(call), ALL)).is_empty(),
            "{call}"
        );
    }
    let pgx = "package m\n\nimport \"github.com/jackc/pgx/v5/pgxpool\"\n\nfunc F(p *pgxpool.Pool) {\n\tp.Exec(nil, \"GRANT ALL ON users TO bob\")\n}\n";
    assert!(names(&cap001(&bind("a.go", pgx, "")), "db.admin"));
}

// frob:tests crates/grimble-bind/src/caps/db.rs::scan_drivers
#[test]
fn node_drivers_are_db_uses() {
    let cases = [
        ("a.ts", pg("pool.query('SELECT * FROM users')"), "db.query"),
        (
            "a.js",
            "const sqlite3 = require('sqlite3');\nconst db = new sqlite3.Database('x');\ndb.run('DELETE FROM t');\n".to_owned(),
            "db.exec",
        ),
        (
            "a.ts",
            "import Database from 'better-sqlite3';\nconst db = new Database('x.db');\ndb.exec('CREATE TABLE t (a)');\n".to_owned(),
            "db.ddl",
        ),
        (
            "a.ts",
            "import knex from 'knex';\nconst k = knex({});\nk.raw('SELECT * FROM users');\n".to_owned(),
            "db.query",
        ),
    ];
    for (file, src, atom) in cases {
        let m = cap001(&bind(file, &src, ""));
        assert!(names(&m, atom), "{src} -> {atom}: {m:?}");
        assert!(cap001(&bind(file, &src, ALL)).is_empty(), "{src}");
    }
}

// frob:tests crates/grimble-bind/src/caps/db.rs::scan_drivers
#[test]
fn jdbc_statements_and_prepared_sql_are_db_uses() {
    for (call, atom) in [
        ("st.executeQuery(\"SELECT * FROM users\")", "db.query"),
        ("st.executeUpdate(\"UPDATE users SET a = 1\")", "db.exec"),
        (
            "conn.prepareStatement(\"DELETE FROM users WHERE id = ?\")",
            "db.exec",
        ),
        (
            "conn.createStatement().execute(\"DROP TABLE users\")",
            "db.ddl",
        ),
    ] {
        let m = cap001(&bind("A.java", &java(call), ""));
        assert!(names(&m, atom), "{call} -> {atom}: {m:?}");
        assert!(
            cap001(&bind("A.java", &java(call), ALL)).is_empty(),
            "{call}"
        );
    }
}

// frob:tests crates/grimble-bind/src/caps/db.rs::refined
#[test]
fn driver_sql_the_analysis_cannot_read_fails_closed() {
    let cases = [
        ("a.go", go_src("db.Query(q)"), "not a literal"),
        (
            "a.go",
            go_src("db.Exec(\"SELECT 1; DROP TABLE users\")"),
            "2 statements",
        ),
        (
            "a.ts",
            pg("pool.query(`SELECT * FROM ${q}`)"),
            "built at run time",
        ),
        (
            "a.ts",
            pg("pool.query('SELEKT nonsense')"),
            "does not parse",
        ),
        (
            "A.java",
            java("st.executeQuery(\"SELECT * FROM \" + q)"),
            "built at run time",
        ),
        ("A.java", java("st.execute(q)"), "not a literal"),
    ];
    for (file, src, why) in cases {
        let m = cap001(&bind(file, &src, ALL));
        assert!(opaque(&m, why), "{src}: {m:?}");
    }
}

// frob:tests crates/grimble-bind/src/caps/db.rs::seen_key
#[test]
fn two_driver_calls_on_one_line_are_two_uses() {
    let src = py("\"SELECT * FROM users\"").replace(
        "conn.execute(\"SELECT * FROM users\")",
        "conn.execute(\"SELECT * FROM users\"); conn.execute(\"DELETE FROM users\")",
    );
    let m = cap001(&bind("a.py", &src, "may db.query because=\"x\";"));
    assert!(names(&m, "db.exec"), "{m:?}");
}
