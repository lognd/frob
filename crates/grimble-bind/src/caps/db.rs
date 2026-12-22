//! Database driver calls refined by their SQL (capabilities.md 3.5.1).
//!
//! A driver call is first a use of the grouping atom `db`; its literal SQL (`sql::classify`)
//! turns it into one `db.query`, `db.exec`, `db.ddl` or `db.admin` use per operation and table,
//! each carrying `engine:table` for a `table`/`engine`-scoped grant (`grimble_model::args`,
//! [`ArgKind::Table`](grimble_model::args::ArgKind::Table)). SQL that is not a literal, does not
//! parse or is not one statement is one `unbounded-effect/opaque-value` use naming why. A statement
//! whose tables the text does not fix carries no table, so only a grant without one clears it.
//!
//! Python DB-API calls come from the receiver families (`scan_python_receivers`); Go
//! (`database/sql`, pgx), TypeScript and JavaScript (pg, better-sqlite3, sqlite3, knex `raw`) and
//! Java (JDBC) calls come from [`scan_drivers`], which matches import-resolved call paths
//! (`gob_symbols::path_uses`) against [`DRIVERS`].

// frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV

use std::collections::BTreeSet;

use gob_symbols::{ArgValue, CallArgs};
use grimble_model::args::{UNKNOWN_ENGINE, is_table_name};

use super::db_rust;
use super::{UNBOUNDED_OPAQUE, Use, Uses, last_segment, owner_of_use, route, scan_files, unit_at};
use crate::eval::Cx;
use crate::sql::{Dialect, SqlFacts, SqlOp, classify, classify_any};

/// The grouping atom a database driver call is found under before its SQL is read.
pub(super) const DB_ATOM: &str = "db";

/// Keyword names the DB-API drivers give the SQL argument of `execute`.
const SQL_KWARGS: &[&str] = &["sql", "query", "operation"];

/// The calls of one driver: its receiver types, the methods that take SQL and where, its engine.
struct Driver {
    lang: &'static str,
    /// Text a file must hold to be read for this driver at all.
    needle: &'static str,
    /// Resolved receiver paths (`database/sql.DB`, `pg.Pool`).
    receivers: &'static [&'static str],
    /// `(method, index of the SQL argument)`.
    methods: &'static [(&'static str, usize)],
    /// The SQL dialect, `None` when the driver serves several engines.
    engine: Option<Dialect>,
}

const GO_SQL_METHODS: &[(&str, usize)] = &[
    ("Query", 0),
    ("QueryRow", 0),
    ("Exec", 0),
    ("Prepare", 0),
    ("QueryContext", 1),
    ("QueryRowContext", 1),
    ("ExecContext", 1),
    ("PrepareContext", 1),
];

const PGX_RECEIVERS: &[&str] = &[
    "github.com/jackc/pgx/v5.Conn",
    "github.com/jackc/pgx/v5.Tx",
    "github.com/jackc/pgx/v5/pgxpool.Pool",
    "github.com/jackc/pgx/v5/pgxpool.Conn",
    "github.com/jackc/pgx/v5/pgxpool.Tx",
    "github.com/jackc/pgx/v4.Conn",
    "github.com/jackc/pgx/v4.Tx",
    "github.com/jackc/pgx/v4/pgxpool.Pool",
    "github.com/jackc/pgx/v4/pgxpool.Conn",
    "github.com/jackc/pgx/v4/pgxpool.Tx",
];

const JDBC_EXECUTE: &[(&str, usize)] = &[
    ("execute", 0),
    ("executeQuery", 0),
    ("executeUpdate", 0),
    ("executeLargeUpdate", 0),
    ("addBatch", 0),
];

/// Every driver call [`scan_drivers`] reads.
const DRIVERS: &[Driver] = &[
    Driver {
        lang: "go",
        needle: "database/sql",
        receivers: &["database/sql.DB", "database/sql.Tx", "database/sql.Conn"],
        methods: GO_SQL_METHODS,
        engine: None,
    },
    Driver {
        lang: "go",
        needle: "jackc/pgx",
        receivers: PGX_RECEIVERS,
        methods: &[("Query", 1), ("QueryRow", 1), ("Exec", 1)],
        engine: Some(Dialect::Postgres),
    },
    Driver {
        lang: "go",
        needle: "jackc/pgx",
        receivers: &[
            "github.com/jackc/pgx/v5.Conn",
            "github.com/jackc/pgx/v4.Conn",
        ],
        methods: &[("Prepare", 2)],
        engine: Some(Dialect::Postgres),
    },
    Driver {
        lang: "typescript",
        needle: "pg",
        receivers: &["pg.Pool", "pg.Client", "pg.PoolClient"],
        methods: &[("query", 0)],
        engine: Some(Dialect::Postgres),
    },
    Driver {
        lang: "typescript",
        needle: "better-sqlite3",
        receivers: &["better-sqlite3", "better-sqlite3.Database"],
        methods: &[("prepare", 0), ("exec", 0)],
        engine: Some(Dialect::Sqlite),
    },
    Driver {
        lang: "typescript",
        needle: "sqlite3",
        receivers: &["sqlite3.Database"],
        methods: &[
            ("run", 0),
            ("all", 0),
            ("get", 0),
            ("each", 0),
            ("exec", 0),
            ("prepare", 0),
        ],
        engine: Some(Dialect::Sqlite),
    },
    Driver {
        lang: "typescript",
        needle: "knex",
        receivers: &["knex"],
        methods: &[("raw", 0)],
        engine: None,
    },
    Driver {
        lang: "java",
        needle: "java.sql",
        receivers: &["java.sql.Statement", "java.sql.Connection.createStatement"],
        methods: JDBC_EXECUTE,
        engine: None,
    },
    Driver {
        lang: "java",
        needle: "java.sql",
        receivers: &["java.sql.Connection"],
        methods: &[("prepareStatement", 0), ("prepareCall", 0)],
        engine: None,
    },
];

/// One resolved driver call: where its SQL is and in which dialect.
struct DriverCall {
    method: &'static str,
    sql_at: usize,
    engine: Option<Dialect>,
}

/// The driver call `path` names in `lang`, if any.
// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
fn driver_call(lang: &str, path: &str) -> Option<DriverCall> {
    let (receiver, method) = path.rsplit_once('.')?;
    DRIVERS
        .iter()
        .filter(|d| d.lang == lang && d.receivers.contains(&receiver))
        .find_map(|d| {
            let (m, at) = d.methods.iter().find(|(m, _)| *m == method)?;
            Some(DriverCall {
                method: m,
                sql_at: *at,
                engine: d.engine,
            })
        })
}

/// True when `src` may hold a call of some `lang` driver: the cheap filter before a parse.
// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
fn mentions_driver(lang: &str, src: &str) -> bool {
    DRIVERS
        .iter()
        .any(|d| d.lang == lang && src.contains(d.needle))
}

/// The dedupe key of a use in a pass's `seen` set: a `db` call is keyed by its byte offset, so
/// two calls on one line (each with its own SQL) are two uses.
// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
pub(super) fn seen_key(u: &Use) -> (String, Option<u32>, String, bool) {
    let atom = match (u.atom.as_str(), u.offset) {
        (DB_ATOM, Some(at)) => format!("{DB_ATOM}@{at}"),
        _ => u.atom.clone(),
    };
    (u.unit.clone(), u.line, atom, u.certain)
}

/// The uses a Python DB-API call `base` of the `db` grouping atom stands for, in the dialect of the
/// driver `module` (see [`refined`]). Any other use is returned unchanged.
// frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
pub(super) fn refine_python(
    calls: &mut Option<Vec<CallArgs>>,
    src: &str,
    module: &str,
    base: Use,
) -> Vec<Use> {
    if base.atom != DB_ATOM {
        return vec![base];
    }
    let calls = calls.get_or_insert_with(|| gob_symbols::call_args("python", src));
    let method = last_segment(&base.callee).to_owned();
    let sql = call_at(calls, base.offset, &method).and_then(python_sql);
    refined(sql, Dialect::of_engine(module), base)
}

/// The literal SQL a Python call passes: its first positional argument, or the `sql` / `query` /
/// `operation` keyword.
// frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
fn python_sql(call: &CallArgs) -> Result<String, &'static str> {
    let arg = call
        .args
        .first()
        .or_else(|| SQL_KWARGS.iter().find_map(|k| call.kwargs.get(*k)));
    literal_sql(arg, call.splat)
}

/// The call at byte `offset` whose callee ends in `method` (a chained call shares its offset with
/// the calls it is built on); `Err` when there is none.
// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
fn call_at<'c>(
    calls: &'c [CallArgs],
    offset: Option<usize>,
    method: &str,
) -> Result<&'c CallArgs, &'static str> {
    offset
        .and_then(|o| {
            calls
                .iter()
                .find(|c| c.offset == o && last_segment(&c.callee) == method)
        })
        .ok_or("the call was not found to read its SQL")
}

/// The SQL text of one folded argument; `Err` says why it is not a literal.
// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
pub(super) fn literal_sql(
    arg: Option<&Option<ArgValue>>,
    splat: bool,
) -> Result<String, &'static str> {
    match arg {
        Some(Some(ArgValue::Str(s))) => Ok(s.clone()),
        Some(Some(ArgValue::Prefix(_))) => Err("the SQL is built at run time"),
        None if splat => Err("the SQL is passed through a splat"),
        _ => Err("the SQL is not a literal string"),
    }
}

/// The uses one driver call `base` stands for, given its SQL text (or why there is none) and the
/// driver's engine: one per operation and table, or one opaque-value use naming why the SQL is
/// unresolved.
// frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
pub(super) fn refined(
    sql: Result<String, &'static str>,
    engine: Option<Dialect>,
    base: Use,
) -> Vec<Use> {
    let facts = match sql {
        Ok(text) => engine.map_or_else(|| classify_any(&text), |d| classify(d, &text)),
        Err(why) => SqlFacts {
            reasons: vec![why.to_owned()],
            ..SqlFacts::default()
        },
    };
    tracing::debug!(file = %base.file, line = ?base.line, ?engine, ops = ?facts.ops, resolved = facts.resolved, "database call classified");
    if !facts.resolved {
        let why = facts.reasons.join("; ");
        return vec![Use {
            atom: UNBOUNDED_OPAQUE.to_owned(),
            callee: format!("{} (SQL unresolved: {why})", base.callee),
            ..base
        }];
    }
    let engine = engine.map_or(UNKNOWN_ENGINE, Dialect::engine);
    facts
        .ops
        .iter()
        .flat_map(|op| op_uses(&facts, *op, engine, &base))
        .collect()
}

/// The uses of one operation: one per table it touches, each carrying `engine:table`; one with
/// `engine:` when it names no table; one with no argument (and the reason in its callee) when the
/// tables are not known or a name is one no grant can state.
// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
fn op_uses(facts: &SqlFacts, op: SqlOp, engine: &str, base: &Use) -> Vec<Use> {
    let one = |arg: Option<String>, callee: String| Use {
        atom: op.atom().to_owned(),
        callee,
        arg,
        ..base.clone()
    };
    if let Some(why) = &facts.opaque_tables {
        return vec![one(
            None,
            format!("{} (tables unknown: {why})", base.callee),
        )];
    }
    let tables = facts.tables_of(op);
    if tables.is_empty() {
        return vec![one(Some(format!("{engine}:")), base.callee.clone())];
    }
    tables
        .iter()
        .map(|t| {
            let arg = is_table_name(t).then(|| format!("{engine}:{t}"));
            let mut u = one(arg, base.callee.clone());
            u.delete = facts.deletes.contains(t);
            u
        })
        .collect()
}

/// Go, TypeScript/JavaScript and Java database driver calls (see [`DRIVERS`]): each
/// import-resolved call of a driver method is refined by its SQL argument and routed to the owner
/// of its unit. A receiver of unproven type (`maybe`) is a May use.
// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
pub(super) fn scan_drivers(cx: &Cx<'_>, uses: &mut Uses) {
    let mut added = 0usize;
    for path in scan_files(cx) {
        let Some(code) = cx.code.file(path) else {
            continue;
        };
        let lang = code.language.as_str();
        let Some(src) = code.source() else { continue };
        if lang == "rust" {
            if db_rust::mentions_driver(&src) {
                added += db_rust::scan_file(cx, path, &src, uses);
            }
            continue;
        }
        if !mentions_driver(lang, &src) {
            continue;
        }
        added += scan_driver_file(cx, path, lang, &src, uses);
    }
    tracing::info!(added, "database driver uses added");
}

/// The driver uses of one file; returns how many were routed.
// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
fn scan_driver_file(cx: &Cx<'_>, path: &str, lang: &str, src: &str, uses: &mut Uses) -> usize {
    let Some(code) = cx.code.file(path) else {
        return 0;
    };
    let Some(symbols) = code.symbols() else {
        return 0;
    };
    let file_unit = gob_symbols::Symref::file(path).to_string();
    let mut calls: Option<Vec<CallArgs>> = None;
    let mut seen: BTreeSet<(usize, String)> = BTreeSet::new();
    let mut added = 0usize;
    for pu in gob_symbols::path_uses(lang, src) {
        let Some(driver) = driver_call(lang, &pu.path) else {
            continue;
        };
        if !pu.call || pu.computed || !seen.insert((pu.offset, pu.path.clone())) {
            continue;
        }
        let (unit, qual) = unit_at(cx, symbols, &file_unit, pu.offset);
        let Some(owner) = owner_of_use(cx, &unit, path) else {
            tracing::debug!(file = path, unit = %unit, "driver use has no ownership unit");
            continue;
        };
        let calls = calls.get_or_insert_with(|| gob_symbols::sql_call_args(lang, src));
        let sql = call_at(calls, Some(pu.offset), driver.method)
            .and_then(|c| literal_sql(c.args.get(driver.sql_at), c.splat));
        let base = Use {
            atom: DB_ATOM.to_owned(),
            file: path.to_owned(),
            unit,
            qual,
            line: Some(pu.line),
            offset: Some(pu.offset),
            callee: pu.path.clone(),
            certain: !pu.maybe,
            arg: None,
            origin: None,
            delete: false,
        };
        for u in refined(sql, driver.engine, base) {
            tracing::debug!(file = path, line = pu.line, atom = %u.atom, arg = ?u.arg, "database driver use");
            added += 1;
            route(uses, &owner, u);
        }
    }
    added
}
