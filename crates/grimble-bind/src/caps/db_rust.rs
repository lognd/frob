//! Rust database driver calls refined by their SQL (ticket 01MAF11QNSVPH1BWNP8C0QB33H).
//!
//! Two shapes are read, both classified like every other driver call (`db::refined`):
//!
//! * a function call whose import-resolved path names a query builder that takes the SQL text
//!   (`sqlx::query("..")`, `diesel::sql_query("..")`), matched against [`PATH_CALLS`]; and
//! * a method call on a receiver `rstype` resolves to a driver type (`rusqlite::Connection`,
//!   `postgres::Client`, `tokio_postgres::Client`, `mysql::Conn`, a diesel connection), matched
//!   against [`TYPED_CALLS`]. A receiver whose type is unprovable is not reported: `execute` and
//!   `query` are far too common method names to read without the type.
//!
//! The SQL is the literal argument at the table's index; a built string is `opaque-value`. Query
//! DSLs that never spell SQL (diesel's `table.load(..)`) and the `sqlx::query!` macros are not read.

// frob:ticket 01MAF11QNSVPH1BWNP8C0QB33H

use gob_symbols::CallArgs;

use super::db::{DB_ATOM, literal_sql, refined};
use super::rstype::{self, TypedCall};
use super::{Use, Uses, last_segment, owner_of_use, route, unit_at};
use crate::eval::Cx;
use crate::sql::Dialect;

/// One driver entry: the resolved name, where its SQL is, and the engine (`None` when it serves several).
type Entry = (&'static str, usize, Option<Dialect>);

/// Query builders called as functions; the name is the path `path_uses` resolves.
const PATH_CALLS: &[Entry] = &[
    ("sqlx::query", 0, None),
    ("sqlx::query_as", 0, None),
    ("sqlx::query_scalar", 0, None),
    ("sqlx::query_with", 0, None),
    ("sqlx::query_as_with", 0, None),
    ("sqlx::query_scalar_with", 0, None),
    ("sqlx::raw_sql", 0, None),
    ("diesel::sql_query", 0, None),
];

const RUSQLITE: Option<Dialect> = Some(Dialect::Sqlite);
const POSTGRES: Option<Dialect> = Some(Dialect::Postgres);
const MYSQL: Option<Dialect> = Some(Dialect::MySql);

/// Methods of a rusqlite `Connection` or `Transaction` that take SQL.
const RUSQLITE_METHODS: &[&str] = &[
    "execute",
    "execute_batch",
    "prepare",
    "prepare_cached",
    "query_row",
    "query_row_and_then",
];

/// Methods of a `postgres` or `tokio_postgres` client or transaction that take SQL.
const POSTGRES_METHODS: &[&str] = &[
    "execute",
    "query",
    "query_one",
    "query_opt",
    "prepare",
    "batch_execute",
    "simple_query",
    "copy_in",
    "copy_out",
];

/// Methods of a `mysql` connection that take SQL.
const MYSQL_METHODS: &[&str] = &[
    "query",
    "query_iter",
    "query_first",
    "query_map",
    "query_fold",
    "query_drop",
    "prep",
    "exec",
    "exec_iter",
    "exec_first",
    "exec_drop",
    "exec_map",
    "exec_batch",
];

/// The receiver types of one engine, the methods that take SQL (at argument 0) and the engine.
const RECEIVERS: &[(&[&str], &[&str], Option<Dialect>)] = &[
    (
        &["rusqlite::Connection", "rusqlite::Transaction"],
        RUSQLITE_METHODS,
        RUSQLITE,
    ),
    (
        &[
            "postgres::Client",
            "postgres::Transaction",
            "tokio_postgres::Client",
            "tokio_postgres::Transaction",
        ],
        POSTGRES_METHODS,
        POSTGRES,
    ),
    (
        &["mysql::Conn", "mysql::PooledConn", "mysql::Transaction"],
        MYSQL_METHODS,
        MYSQL,
    ),
    (&["diesel::pg::PgConnection"], &["batch_execute"], POSTGRES),
    (
        &["diesel::sqlite::SqliteConnection"],
        &["batch_execute"],
        RUSQLITE,
    ),
    (
        &["diesel::mysql::MysqlConnection"],
        &["batch_execute"],
        MYSQL,
    ),
];

/// Text a Rust file must hold to be read at all: the crate names of every driver above.
const NEEDLES: &[&str] = &["sqlx", "diesel", "rusqlite", "postgres", "mysql"];

/// True when `src` may call a Rust database driver: the cheap filter before two parses.
// frob:ticket 01MAF11QNSVPH1BWNP8C0QB33H
pub(super) fn mentions_driver(src: &str) -> bool {
    NEEDLES.iter().any(|n| src.contains(n))
}

/// The engine and SQL argument index of the typed call `ty.method`, if it names a driver call.
// frob:ticket 01MAF11QNSVPH1BWNP8C0QB33H
fn typed_entry(ty: &str, method: &str) -> Option<(usize, Option<Dialect>)> {
    RECEIVERS
        .iter()
        .find(|(types, methods, _)| types.contains(&ty) && methods.contains(&method))
        .map(|(_, _, engine)| (0, *engine))
}

/// One driver call found in a file, before its SQL is read.
struct Found {
    offset: usize,
    line: u32,
    callee: String,
    method: String,
    sql_at: usize,
    engine: Option<Dialect>,
    certain: bool,
}

/// The driver calls that are function calls of a resolved path.
// frob:ticket 01MAF11QNSVPH1BWNP8C0QB33H
fn path_calls(src: &str) -> Vec<Found> {
    gob_symbols::path_uses("rust", src)
        .into_iter()
        .filter(|pu| pu.call && !pu.computed)
        .filter_map(|pu| {
            let (name, sql_at, engine) = PATH_CALLS.iter().find(|(n, ..)| *n == pu.path)?;
            Some(Found {
                offset: pu.offset,
                line: pu.line,
                callee: (*name).to_owned(),
                method: (*name).rsplit("::").next().unwrap_or(name).to_owned(),
                sql_at: *sql_at,
                engine: *engine,
                certain: !pu.maybe,
            })
        })
        .collect()
}

/// The driver calls that are method calls on a receiver of a driver type.
// frob:ticket 01MAF11QNSVPH1BWNP8C0QB33H
fn method_calls(src: &str) -> Vec<Found> {
    rstype::typed_calls(src)
        .into_iter()
        .filter_map(|c: TypedCall| {
            let ty = c.ty?;
            let (sql_at, engine) = typed_entry(&ty, &c.method)?;
            Some(Found {
                offset: c.offset,
                line: c.line,
                callee: format!("{ty}.{}", c.method),
                method: c.method,
                sql_at,
                engine,
                certain: true,
            })
        })
        .collect()
}

/// `callee` without a trailing turbofish; a chained call that merely contains one is left whole.
// frob:ticket 01MAF11QNSVPH1BWNP8C0QB33H
fn without_turbofish(callee: &str) -> &str {
    match callee.split_once("::<") {
        Some((head, _)) if callee.ends_with('>') => head,
        _ => callee,
    }
}

/// The call at byte `offset` whose callee, turbofish removed (`query_as::<_, T>`), ends in `method`.
// frob:ticket 01MAF11QNSVPH1BWNP8C0QB33H
fn call_here<'c>(
    calls: &'c [CallArgs],
    offset: usize,
    method: &str,
) -> Result<&'c CallArgs, &'static str> {
    calls
        .iter()
        .find(|c| c.offset == offset && last_segment(without_turbofish(&c.callee)) == method)
        .ok_or("the call was not found to read its SQL")
}

/// The Rust driver uses of one file; returns how many were routed.
// frob:ticket 01MAF11QNSVPH1BWNP8C0QB33H
pub(super) fn scan_file(cx: &Cx<'_>, path: &str, src: &str, uses: &mut Uses) -> usize {
    let Some(symbols) = cx.code.file(path).and_then(|c| c.symbols()) else {
        return 0;
    };
    let file_unit = gob_symbols::Symref::file(path).to_string();
    let mut found = path_calls(src);
    found.extend(method_calls(src));
    let calls: Vec<CallArgs> = gob_symbols::sql_call_args("rust", src);
    let mut added = 0usize;
    for f in found {
        let (unit, qual) = unit_at(cx, symbols, &file_unit, f.offset);
        let Some(owner) = owner_of_use(cx, &unit, path) else {
            tracing::debug!(file = path, unit = %unit, "rust driver use has no ownership unit");
            continue;
        };
        let sql = call_here(&calls, f.offset, &f.method)
            .and_then(|c| literal_sql(c.args.get(f.sql_at), c.splat));
        let base = Use {
            atom: DB_ATOM.to_owned(),
            file: path.to_owned(),
            unit,
            qual,
            line: Some(f.line),
            offset: Some(f.offset),
            callee: f.callee,
            certain: f.certain,
            arg: None,
            origin: None,
            delete: false,
        };
        for u in refined(sql, f.engine, base) {
            tracing::debug!(file = path, line = f.line, atom = %u.atom, arg = ?u.arg, "rust database driver use");
            added += 1;
            route(uses, &owner, u);
        }
    }
    added
}
