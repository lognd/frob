//! What one literal SQL string does: the `db` sub-atoms it uses and the tables it names.
//!
//! [`classify`] parses the text with `sqlparser` in one dialect and returns [`SqlFacts`]: the
//! operations (`db.query`, `db.exec`, `db.ddl`, `db.admin`), the qualified tables, and whether the
//! text was resolved at all. It is a pure function of the dialect and the text.
//!
//! Fail closed (capabilities.md 3.5, unknown fails by default): a text that does not parse, holds
//! more or fewer than one statement, or is a statement kind not mapped here is unresolved, with
//! the reason. Bind placeholders (`?`, `?NNN`, `$n`, `:name`, `@name`, `%s`, `%(name)s`) are values,
//! not dynamic SQL, so a statement whose only unknowns are placeholders is resolved.
//!
//! `admin` is privileged work outside rows and schema: roles and privileges, server-side file or
//! program access (`COPY ... PROGRAM`, `COPY ... TO 'file'`, `INTO OUTFILE`, `LOAD DATA`), attaching
//! another database, extensions and the [`DENIED_FUNCTIONS`] (`pg_read_file`, `lo_import`,
//! `dblink`, ...), which make a plain `SELECT` privileged.
//!
//! Tables split into the ones a query reads and the ones the statement itself targets, so a
//! `table`-scoped grant (`may db.query(table="users")`) is checked per operation. A statement whose
//! tables the text does not fix (a common table expression, a table function, a computed name, a
//! prepared statement or procedure run by name) carries [`SqlFacts::opaque_tables`]: no
//! table-scoped grant can clear it (ticket 01MA1314Z8KXX4PBHG5NJSE7JV).

// frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW

use std::collections::BTreeSet;
use std::ops::ControlFlow;

use sqlparser::ast::{
    CopyTarget, CreateFunction, Expr, FromTable, ObjectName, ObjectNamePart, ObjectType, Query,
    Select, Statement, TableFactor, Visit, Visitor,
};
use sqlparser::dialect::{Dialect as SqlDialect, MySqlDialect, PostgreSqlDialect, SQLiteDialect};
use sqlparser::parser::Parser;
use sqlparser::tokenizer::{Token, Tokenizer};

/// The SQL dialects phase 1 reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Dialect {
    /// PostgreSQL (psycopg, asyncpg).
    Postgres,
    /// MySQL and MariaDB (pymysql, mysqlclient).
    MySql,
    /// SQLite (sqlite3, rusqlite).
    Sqlite,
}

impl Dialect {
    /// Every phase-1 dialect, in the order an unknown engine tries them.
    pub const ALL: [Dialect; 3] = [Dialect::Postgres, Dialect::MySql, Dialect::Sqlite];

    /// The dialect of a driver module or engine name (`sqlite3`, `psycopg2`, `pymysql`), `None`
    /// for an engine phase 1 does not know.
    // frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
    #[must_use]
    pub fn of_engine(engine: &str) -> Option<Dialect> {
        let root = engine.split(['.', ':']).next().unwrap_or(engine);
        match root.to_ascii_lowercase().as_str() {
            "sqlite3" | "sqlite" | "aiosqlite" | "rusqlite" | "apsw" => Some(Dialect::Sqlite),
            "psycopg" | "psycopg2" | "asyncpg" | "pg8000" | "postgres" | "postgresql" => {
                Some(Dialect::Postgres)
            }
            "pymysql" | "mysqldb" | "mysql" | "mariadb" | "aiomysql" => Some(Dialect::MySql),
            _ => None,
        }
    }

    /// The engine name a `db` grant's `engine` slot spells (`postgres`, `mysql`, `sqlite`).
    // frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
    #[must_use]
    pub const fn engine(self) -> &'static str {
        match self {
            Dialect::Postgres => "postgres",
            Dialect::MySql => "mysql",
            Dialect::Sqlite => "sqlite",
        }
    }

    // frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
    fn parser_dialect(self) -> Box<dyn SqlDialect> {
        match self {
            Dialect::Postgres => Box::new(PostgreSqlDialect {}),
            Dialect::MySql => Box::new(MySqlDialect {}),
            Dialect::Sqlite => Box::new(SQLiteDialect {}),
        }
    }
}

/// One database operation: the `db` sub-atom a statement uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SqlOp {
    /// Reads rows (`SELECT`, `SHOW`, `COPY ... TO STDOUT`).
    Query,
    /// Changes rows or session state (`INSERT`, `UPDATE`, `DELETE`, transactions, `SET`).
    Exec,
    /// Changes schema (`CREATE TABLE`, `ALTER`, `DROP`, indexes, views).
    Ddl,
    /// Privileged work outside rows and schema (roles, server files, programs, attach, extensions).
    Admin,
}

impl SqlOp {
    /// Every operation, weakest first.
    pub const ALL: [SqlOp; 4] = [SqlOp::Query, SqlOp::Exec, SqlOp::Ddl, SqlOp::Admin];

    /// The atom a use of this operation is reported under (`db.query`).
    // frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
    #[must_use]
    pub const fn atom(self) -> &'static str {
        match self {
            SqlOp::Query => "db.query",
            SqlOp::Exec => "db.exec",
            SqlOp::Ddl => "db.ddl",
            SqlOp::Admin => "db.admin",
        }
    }
}

/// What [`classify`] found in one SQL text.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SqlFacts {
    /// The operations the statement performs; empty when unresolved.
    pub ops: BTreeSet<SqlOp>,
    /// The tables it names, schema-qualified as written (`public.users`), unquoted parts lower-cased;
    /// common table expression names are not tables. The union of `reads` and `writes`.
    pub tables: BTreeSet<String>,
    /// The tables named inside a query (`SELECT ... FROM b`, the source of `INSERT ... SELECT`).
    pub reads: BTreeSet<String>,
    /// The tables the statement itself names outside any query: the target it changes, creates,
    /// drops, copies or grants on (`INSERT INTO a`, `UPDATE a ... FROM b` counts `b` too).
    pub writes: BTreeSet<String>,
    /// The tables a top-level `DELETE` or `TRUNCATE` removes rows from (language-v2 L16); a `USING`
    /// table is read, not deleted from. Empty for every other statement.
    // frob:ticket 01MACRJ7C10GMSW16V2DVHQGQF
    pub deletes: BTreeSet<String>,
    /// Why the set of tables is not known when it is not: a common table expression, a table
    /// function, a computed name, a prepared statement or a procedure run by name. A
    /// table-scoped grant cannot be checked against such a statement, so it fails closed.
    pub opaque_tables: Option<String>,
    /// False when the text could not be classified: parse failure, not one statement, an unmapped
    /// statement kind. Unresolved fails closed.
    pub resolved: bool,
    /// Why the text is unresolved, or why an operation is `admin`.
    pub reasons: Vec<String>,
}

impl SqlFacts {
    /// The tables a use of `op` touches: the reads for `db.query`, the targets for the others.
    // frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
    #[must_use]
    pub fn tables_of(&self, op: SqlOp) -> &BTreeSet<String> {
        if op == SqlOp::Query {
            &self.reads
        } else {
            &self.writes
        }
    }

    // frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
    fn unresolved(reason: String) -> SqlFacts {
        SqlFacts {
            reasons: vec![reason],
            ..SqlFacts::default()
        }
    }
}

/// Functions whose call makes any statement `admin`: server file, program, network and
/// process-control access (lower-case, matched on the last name part).
pub const DENIED_FUNCTIONS: &[&str] = &[
    // PostgreSQL server files and directories
    "pg_read_file",
    "pg_read_binary_file",
    "pg_ls_dir",
    "pg_stat_file",
    "pg_ls_logdir",
    "pg_ls_waldir",
    "pg_ls_tmpdir",
    "pg_ls_archive_statusdir",
    "pg_file_write",
    "pg_file_rename",
    "pg_file_unlink",
    "pg_file_sync",
    "pg_logdir_ls",
    // PostgreSQL large objects to and from server files
    "lo_import",
    "lo_export",
    // PostgreSQL remote connections (dblink)
    "dblink",
    "dblink_exec",
    "dblink_connect",
    "dblink_connect_u",
    "dblink_send_query",
    "dblink_open",
    "dblink_fetch",
    // PostgreSQL server and backend control, settings and dynamic SQL in a string
    "pg_terminate_backend",
    "pg_cancel_backend",
    "pg_reload_conf",
    "pg_rotate_logfile",
    "pg_promote",
    "pg_switch_wal",
    "pg_create_restore_point",
    "set_config",
    "query_to_xml",
    "query_to_xml_and_xmlschema",
    "query_to_xmlschema",
    // MySQL server files and user-defined command execution
    "load_file",
    "sys_exec",
    "sys_eval",
    // SQLite extension loading and shell file functions
    "load_extension",
    "readfile",
    "writefile",
    "edit",
    "fts3_tokenizer",
    // SQL Server command execution and ad-hoc remote sources (phase 2 dialect, named early)
    "xp_cmdshell",
    "openrowset",
    "opendatasource",
];

/// Keyword pairs that make a statement `admin` even where the parser has no node for them
/// (`SELECT ... INTO OUTFILE` is MySQL only), with the reason. A text holding one that does not
/// parse stays unresolved, and the reason names the pair.
const ADMIN_KEYWORD_PAIRS: &[(&str, &str, &str)] = &[
    ("into", "outfile", "reads or writes server files"),
    ("into", "dumpfile", "reads or writes server files"),
    ("load", "data", "reads or writes server files"),
    ("load", "xml", "reads or writes server files"),
    ("create", "user", "creates or changes a role or user"),
    ("create", "role", "creates or changes a role or user"),
    ("alter", "user", "creates or changes a role or user"),
    ("alter", "role", "creates or changes a role or user"),
];

/// Classifies one SQL text in `dialect`.
// frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
#[must_use]
pub fn classify(dialect: Dialect, sql: &str) -> SqlFacts {
    let text = match bind_placeholders(dialect, sql) {
        Ok(t) => t,
        Err(why) => return SqlFacts::unresolved(why),
    };
    let parser_dialect = dialect.parser_dialect();
    let markers = match admin_markers(parser_dialect.as_ref(), &text) {
        Ok(m) => m,
        Err(why) => return SqlFacts::unresolved(why),
    };
    let statement = match one_statement(parser_dialect.as_ref(), &text) {
        Ok(s) => s,
        Err(why) => return SqlFacts::unresolved(with_markers(why, &markers)),
    };
    let mut facts = facts_of(&statement);
    if facts.resolved && !markers.is_empty() {
        facts.ops.insert(SqlOp::Admin);
        facts.reasons.extend(markers);
    }
    tracing::debug!(?dialect, ops = ?facts.ops, resolved = facts.resolved, "sql classified");
    facts
}

/// Classifies `sql` for an engine whose dialect is not known: every phase-1 dialect that parses it
/// must agree on the operations and tables, and at least one must parse it; otherwise unresolved.
// frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
#[must_use]
pub fn classify_any(sql: &str) -> SqlFacts {
    let all: Vec<SqlFacts> = Dialect::ALL.iter().map(|d| classify(*d, sql)).collect();
    let parsed: Vec<&SqlFacts> = all.iter().filter(|f| f.resolved).collect();
    let Some(first) = parsed.first() else {
        let why = all.first().and_then(|f| f.reasons.first()).cloned();
        return SqlFacts::unresolved(why.unwrap_or_else(|| "no dialect parses the text".into()));
    };
    if parsed.iter().all(|f| same_facts(f, first)) {
        (*first).clone()
    } else {
        SqlFacts::unresolved("the engine is not known and the dialects disagree on the text".into())
    }
}

/// True when two dialects read the same operations and the same tables, read and written.
// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
fn same_facts(a: &SqlFacts, b: &SqlFacts) -> bool {
    a.ops == b.ops
        && a.reads == b.reads
        && a.writes == b.writes
        && a.opaque_tables.is_some() == b.opaque_tables.is_some()
}

/// The text with the Python DB-API `format` / `pyformat` placeholders (`%s`, `%(name)s`) rewritten
/// to the dialect's own (`$n` in PostgreSQL, `?` elsewhere) and `%%` to `%`, outside quoted
/// strings; other `%` text is kept for the parser to judge.
// frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
fn bind_placeholders(dialect: Dialect, sql: &str) -> Result<String, String> {
    if sql.trim().is_empty() {
        return Err("the SQL text is empty".into());
    }
    let mut out = Rewritten {
        text: String::with_capacity(sql.len()),
        dialect,
        bound: 0,
    };
    let mut quote: Option<char> = None;
    let mut rest = sql;
    while let Some(ch) = rest.chars().next() {
        rest = &rest[ch.len_utf8()..];
        if let Some(q) = quote {
            quote = (ch != q).then_some(q);
            out.text.push(ch);
        } else if matches!(ch, '\'' | '"' | '`') {
            quote = Some(ch);
            out.text.push(ch);
        } else if ch == '%' {
            rest = out.percent(rest);
        } else {
            out.text.push(ch);
        }
    }
    Ok(out.text)
}

/// The text being rewritten and how many bind placeholders it holds so far.
struct Rewritten {
    text: String,
    dialect: Dialect,
    bound: usize,
}

impl Rewritten {
    /// Rewrites the directive after one `%` and returns the text after it.
    // frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
    fn percent<'a>(&mut self, rest: &'a str) -> &'a str {
        if let Some(r) = rest.strip_prefix('s') {
            self.placeholder();
            return r;
        }
        if let Some(r) = rest.strip_prefix('%') {
            self.text.push('%');
            return r;
        }
        if let Some(named) = rest.strip_prefix('(')
            && let Some((name, r)) = named.split_once(")s")
            && !name.is_empty()
            && name.chars().all(|c| c.is_alphanumeric() || c == '_')
        {
            self.placeholder();
            return r;
        }
        self.text.push('%');
        rest
    }

    /// Appends one bind placeholder in the dialect's own spelling.
    // frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
    fn placeholder(&mut self) {
        self.bound += 1;
        if self.dialect == Dialect::Postgres {
            self.text.push('$');
            self.text.push_str(&self.bound.to_string());
        } else {
            self.text.push('?');
        }
    }
}

/// The admin keyword pairs the tokens of `text` hold outside strings and comments.
// frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
fn admin_markers(dialect: &dyn SqlDialect, text: &str) -> Result<Vec<String>, String> {
    let tokens = Tokenizer::new(dialect, text)
        .tokenize()
        .map_err(|e| format!("the SQL text does not tokenize: {e}"))?;
    let words: Vec<String> = tokens
        .iter()
        .filter(|t| !matches!(t, Token::Whitespace(_)))
        .map(|t| match t {
            Token::Word(w) => w.value.to_ascii_lowercase(),
            _ => String::new(),
        })
        .collect();
    let mut found = Vec::new();
    for pair in words.windows(2) {
        if let Some((a, b, why)) = ADMIN_KEYWORD_PAIRS
            .iter()
            .find(|(a, b, _)| pair[0] == *a && pair[1] == *b)
        {
            found.push(format!(
                "`{} {}` {why}",
                a.to_ascii_uppercase(),
                b.to_ascii_uppercase()
            ));
        }
    }
    Ok(found)
}

/// The one statement of `text`; an error names why there is not exactly one.
// frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
fn one_statement(dialect: &dyn SqlDialect, text: &str) -> Result<Statement, String> {
    let mut statements = Parser::parse_sql(dialect, text)
        .map_err(|e| format!("the SQL text does not parse: {e}"))?;
    match statements.len() {
        1 => Ok(statements.remove(0)),
        0 => Err("the SQL text holds no statement".into()),
        n => Err(format!(
            "the SQL text holds {n} statements; stacked statements are not classified"
        )),
    }
}

// frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
fn with_markers(why: String, markers: &[String]) -> String {
    if markers.is_empty() {
        why
    } else {
        format!("{why} (it holds {})", markers.join(", "))
    }
}

/// The facts of one parsed statement: its own operation, every nested statement's, and what the
/// visitor finds below it.
// frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
// frob:ticket 01MAEQRTMVZBA0SGTKEWMGWXXS
fn facts_of(statement: &Statement) -> SqlFacts {
    let mut walk = Walk::default();
    // `Walk` never breaks (`Break = ()`), so the flow carries no failure to report.
    if statement.visit(&mut walk).is_break() {
        walk.opaque("the statement walk stopped early");
    }
    if let Some(why) = walk.unmapped {
        return SqlFacts::unresolved(why);
    }
    if walk.ops.is_empty() && matches!(statement, Statement::Query(_)) {
        // `VALUES (1)` reads nothing yet is a query
        walk.ops.insert(SqlOp::Query);
    }
    let reads = walk.tables(&walk.reads);
    let writes = walk.tables(&walk.writes);
    let deletes = deleted_tables(statement)
        .iter()
        .map(|n| qualified(n))
        .filter(|n| writes.contains(n))
        .collect();
    SqlFacts {
        ops: walk.ops,
        tables: reads.union(&writes).cloned().collect(),
        deletes,
        reads,
        writes,
        opaque_tables: walk.opaque_tables,
        resolved: true,
        reasons: walk.reasons,
    }
}

/// The tables a top-level `DELETE` (its `FROM` targets, or the multi-table list) or `TRUNCATE` removes rows from.
// frob:ticket 01MACRJ7C10GMSW16V2DVHQGQF
fn deleted_tables(statement: &Statement) -> Vec<&ObjectName> {
    match statement {
        Statement::Delete(d) if !d.tables.is_empty() => d.tables.iter().collect(),
        Statement::Delete(d) => {
            let (FromTable::WithFromKeyword(from) | FromTable::WithoutKeyword(from)) = &d.from;
            from.iter()
                .filter_map(|t| match &t.relation {
                    TableFactor::Table { name, .. } => Some(name),
                    _ => None,
                })
                .collect()
        }
        Statement::Truncate(t) => t.table_names.iter().map(|n| &n.name).collect(),
        _ => Vec::new(),
    }
}

/// What a walk over one statement collects.
#[derive(Default)]
struct Walk {
    ops: BTreeSet<SqlOp>,
    /// Relations named inside a query, and outside every query.
    reads: BTreeSet<String>,
    writes: BTreeSet<String>,
    /// How many queries enclose the node being visited.
    query_depth: usize,
    ctes: BTreeSet<String>,
    table_functions: BTreeSet<String>,
    opaque_tables: Option<String>,
    reasons: Vec<String>,
    unmapped: Option<String>,
}

impl Walk {
    /// The relations of `named` that are tables: common table expressions and table functions
    /// are not.
    // frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
    fn tables(&self, named: &BTreeSet<String>) -> BTreeSet<String> {
        named
            .iter()
            .filter(|r| !self.ctes.contains(*r) && !self.table_functions.contains(*r))
            .cloned()
            .collect()
    }

    /// Records the first reason the statement's tables are not known.
    // frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
    fn opaque(&mut self, why: &str) {
        if self.opaque_tables.is_none() {
            self.opaque_tables = Some(why.to_owned());
        }
    }

    // frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
    fn deny_function(&mut self, name: &ObjectName) {
        let Some(last) = last_part(name) else { return };
        if DENIED_FUNCTIONS.contains(&last.as_str()) {
            self.ops.insert(SqlOp::Admin);
            self.reasons.push(format!(
                "calls `{last}`, which reaches outside the database"
            ));
        }
    }
}

impl Visitor for Walk {
    type Break = ();

    // frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
    // frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
    fn pre_visit_statement(&mut self, statement: &Statement) -> ControlFlow<()> {
        match statement_ops(statement) {
            Ok((ops, reason)) => {
                self.ops.extend(ops);
                self.reasons.extend(reason);
            }
            Err(why) => self.unmapped = Some(why),
        }
        if let Statement::Call(f) = statement {
            self.deny_function(&f.name);
        }
        if let Some(why) = opaque_statement(statement) {
            self.opaque(why);
        }
        self.writes.extend(dropped_tables(statement));
        ControlFlow::Continue(())
    }

    // frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
    // frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
    fn pre_visit_query(&mut self, query: &Query) -> ControlFlow<()> {
        self.query_depth += 1;
        if let Some(with) = &query.with {
            // a CTE name may hide a table of the same name in one scope and not another
            self.opaque("a common table expression names a derived table");
            for cte in &with.cte_tables {
                self.ctes.insert(ident_text(&cte.alias.name));
            }
        }
        ControlFlow::Continue(())
    }

    // frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
    fn post_visit_query(&mut self, _query: &Query) -> ControlFlow<()> {
        self.query_depth = self.query_depth.saturating_sub(1);
        ControlFlow::Continue(())
    }

    // frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
    fn pre_visit_select(&mut self, select: &Select) -> ControlFlow<()> {
        self.ops.insert(SqlOp::Query);
        if select.into.is_some() {
            // `SELECT ... INTO new_table` creates a table
            self.ops.insert(SqlOp::Ddl);
        }
        ControlFlow::Continue(())
    }

    // frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
    // frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
    fn pre_visit_relation(&mut self, relation: &ObjectName) -> ControlFlow<()> {
        if relation
            .0
            .iter()
            .any(|p| matches!(p, ObjectNamePart::Function(_)))
        {
            self.opaque("a table name is computed");
        }
        let name = qualified(relation);
        if self.query_depth > 0 {
            self.reads.insert(name);
        } else {
            self.writes.insert(name);
        }
        ControlFlow::Continue(())
    }

    // frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
    // frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
    fn pre_visit_table_factor(&mut self, factor: &TableFactor) -> ControlFlow<()> {
        match factor {
            TableFactor::Table {
                name,
                args: Some(_),
                ..
            }
            | TableFactor::Function { name, .. } => {
                self.table_functions.insert(qualified(name));
                self.deny_function(name);
                self.opaque("a table function's rows come from code the text does not show");
            }
            _ => {}
        }
        ControlFlow::Continue(())
    }

    // frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
    fn pre_visit_expr(&mut self, expr: &Expr) -> ControlFlow<()> {
        if let Expr::Function(f) = expr {
            self.deny_function(&f.name);
        }
        ControlFlow::Continue(())
    }
}

/// An operation set and the reason it is `admin`, if it is.
type Ops = (Vec<SqlOp>, Option<String>);

/// The operations of `statement` itself (nested statements and selects are visited separately);
/// `Err` names a statement kind that is not mapped, which leaves the text unresolved.
// frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
fn statement_ops(statement: &Statement) -> Result<Ops, String> {
    if let Some(ops) = admin_ops(statement) {
        return Ok(ops);
    }
    if is_query(statement) {
        return Ok((vec![SqlOp::Query], None));
    }
    if is_exec(statement) {
        return Ok((vec![SqlOp::Exec], None));
    }
    if is_ddl(statement) {
        return Ok((vec![SqlOp::Ddl], None));
    }
    if matches!(
        statement,
        Statement::Query(_) | Statement::Explain { .. } | Statement::Prepare { .. }
    ) {
        // the selects or the wrapped statement carry the operations
        return Ok((Vec::new(), None));
    }
    Err(format!(
        "the statement kind `{}` is not classified",
        variant_name(statement)
    ))
}

/// `Some` when `statement` is privileged, with the reason.
// frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
fn admin_ops(statement: &Statement) -> Option<Ops> {
    let why = admin_reason(statement)?;
    Some((vec![SqlOp::Admin], Some(why.to_owned())))
}

/// Why `statement` is privileged, `None` when it is not.
// frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
fn admin_reason(statement: &Statement) -> Option<&'static str> {
    let why = match statement {
        Statement::Grant(_)
        | Statement::GrantRole(_)
        | Statement::Deny(_)
        | Statement::Revoke(_)
        | Statement::RevokeRole(_)
        | Statement::AlterDefaultPrivileges(_) => "grants or revokes privileges",
        Statement::CreateRole(_)
        | Statement::AlterRole { .. }
        | Statement::CreateUser(_)
        | Statement::AlterUser(_) => "creates or changes a role or user",
        Statement::Drop {
            object_type: ObjectType::Role | ObjectType::User | ObjectType::Group,
            ..
        } => "drops a role or user",
        Statement::Copy { target, .. } => return copy_admin(target),
        Statement::AttachDatabase { .. }
        | Statement::AttachDuckDBDatabase { .. }
        | Statement::DetachDuckDBDatabase { .. } => "attaches or detaches another database",
        Statement::CreateExtension(_)
        | Statement::DropExtension(_)
        | Statement::Install { .. }
        | Statement::Load { .. } => "installs or loads an extension",
        Statement::LoadData { .. } => "loads rows from a server file",
        Statement::Pragma { .. } => "a pragma changes engine settings or reads engine state",
        Statement::CreateServer(_)
        | Statement::CreateForeignTable(_)
        | Statement::CreateForeignDataWrapper(_)
        | Statement::CreateUserMapping(_)
        | Statement::CreateConnector(_)
        | Statement::AlterConnector { .. }
        | Statement::DropConnector { .. } => "reaches a foreign server",
        Statement::CreateSecret { .. } | Statement::DropSecret { .. } => "manages a secret",
        Statement::Kill { .. } | Statement::Flush { .. } | Statement::AlterSession { .. } => {
            "controls the server or other sessions"
        }
        Statement::Directory { .. }
        | Statement::Unload { .. }
        | Statement::ExportData(_)
        | Statement::CopyIntoSnowflake { .. }
        | Statement::CreateStage { .. }
        | Statement::Put { .. }
        | Statement::List(_)
        | Statement::Remove(_) => "reads or writes files outside the database",
        Statement::CreateFunction(f) => return function_admin(f),
        _ => return None,
    };
    Some(why)
}

/// Why the tables `statement` touches are not in its text: it runs SQL stored elsewhere.
// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
fn opaque_statement(statement: &Statement) -> Option<&'static str> {
    match statement {
        Statement::Execute { .. } => Some("it runs a prepared statement whose SQL is elsewhere"),
        Statement::Call(_) => Some("it calls a procedure whose tables are not in the text"),
        _ => None,
    }
}

/// The tables and views a `DROP` removes: the parser does not visit them as relations. Any other
/// statement whose target the visitor does not reach names no table, which only a grant for every
/// table clears.
// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
fn dropped_tables(statement: &Statement) -> Vec<String> {
    match statement {
        Statement::Drop {
            object_type: ObjectType::Table | ObjectType::View | ObjectType::MaterializedView,
            names,
            ..
        } => names.iter().map(qualified).collect(),
        _ => Vec::new(),
    }
}

/// A `COPY` to or from a server file or program is privileged; `STDIN` / `STDOUT` is not.
// frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
fn copy_admin(target: &CopyTarget) -> Option<&'static str> {
    match target {
        CopyTarget::Stdin | CopyTarget::Stdout => None,
        CopyTarget::File { .. } => Some("copies to or from a server file"),
        CopyTarget::Program { .. } => Some("runs a server program (`COPY ... PROGRAM`)"),
    }
}

/// A function in a language other than SQL or PL/pgSQL, or loaded from a library, runs code
/// outside the database's control.
// frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
fn function_admin(f: &CreateFunction) -> Option<&'static str> {
    if f.using.is_some() {
        return Some("creates a function from an external library");
    }
    let lang = f.language.as_ref().map(|l| l.value.to_ascii_lowercase());
    match lang.as_deref() {
        None | Some("sql" | "plpgsql") => None,
        Some(_) => Some("creates a function in a language that reaches outside the database"),
    }
}

// frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
fn is_query(statement: &Statement) -> bool {
    match statement {
        Statement::Copy { to, .. } => *to,
        _ => matches!(
            statement,
            Statement::ExplainTable { .. }
                | Statement::ShowFunctions { .. }
                | Statement::ShowVariable { .. }
                | Statement::ShowStatus { .. }
                | Statement::ShowVariables { .. }
                | Statement::ShowCreate { .. }
                | Statement::ShowColumns { .. }
                | Statement::ShowCatalogs { .. }
                | Statement::ShowDatabases { .. }
                | Statement::ShowSchemas { .. }
                | Statement::ShowCharset(_)
                | Statement::ShowObjects(_)
                | Statement::ShowTables { .. }
                | Statement::ShowViews { .. }
                | Statement::ShowCollation { .. }
                | Statement::Fetch { .. }
        ),
    }
}

// frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
fn is_exec(statement: &Statement) -> bool {
    matches!(
        statement,
        Statement::Insert(_)
            | Statement::Update(_)
            | Statement::Delete(_)
            | Statement::Merge(_)
            | Statement::Truncate(_)
            | Statement::Call(_)
            | Statement::Copy { .. }
            | Statement::Execute { .. }
            | Statement::Set(_)
            | Statement::Reset(_)
            | Statement::StartTransaction { .. }
            | Statement::Commit { .. }
            | Statement::Rollback { .. }
            | Statement::Savepoint { .. }
            | Statement::ReleaseSavepoint { .. }
            | Statement::Lock(_)
            | Statement::LockTables { .. }
            | Statement::UnlockTables
            | Statement::Deallocate { .. }
            | Statement::Declare { .. }
            | Statement::Open(_)
            | Statement::Close { .. }
            | Statement::Discard { .. }
            | Statement::Use(_)
            | Statement::Analyze(_)
            | Statement::Vacuum(_)
            | Statement::OptimizeTable { .. }
            | Statement::RefreshMaterializedView(_)
            | Statement::LISTEN { .. }
            | Statement::UNLISTEN { .. }
            | Statement::NOTIFY { .. }
            | Statement::Cache { .. }
            | Statement::UNCache { .. }
    )
}

// frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
fn is_ddl(statement: &Statement) -> bool {
    is_create(statement) || is_alter_or_drop(statement)
}

// frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
fn is_create(statement: &Statement) -> bool {
    matches!(
        statement,
        Statement::CreateView(_)
            | Statement::CreateTable(_)
            | Statement::CreateVirtualTable { .. }
            | Statement::CreateIndex(_)
            | Statement::CreateSchema { .. }
            | Statement::CreateDatabase { .. }
            | Statement::CreateFunction(_)
            | Statement::CreateTrigger(_)
            | Statement::CreateProcedure { .. }
            | Statement::CreateMacro { .. }
            | Statement::CreateSequence { .. }
            | Statement::CreateDomain(_)
            | Statement::CreateType { .. }
            | Statement::CreatePolicy(_)
            | Statement::CreateRule(_)
            | Statement::CreateOperator(_)
            | Statement::CreateOperatorFamily(_)
            | Statement::CreateOperatorClass(_)
            | Statement::CreateTextSearch(_)
            | Statement::CreateAggregate(_)
            | Statement::CreateCollation(_)
            | Statement::Comment { .. }
    )
}

// frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
fn is_alter_or_drop(statement: &Statement) -> bool {
    matches!(
        statement,
        Statement::AlterTable(_)
            | Statement::AlterSchema(_)
            | Statement::AlterIndex { .. }
            | Statement::AlterView(_)
            | Statement::AlterFunction(_)
            | Statement::AlterType(_)
            | Statement::AlterCollation(_)
            | Statement::AlterOperator(_)
            | Statement::AlterOperatorFamily(_)
            | Statement::AlterOperatorClass(_)
            | Statement::AlterTextSearch(_)
            | Statement::AlterPolicy(_)
            | Statement::AlterTrigger(_)
            | Statement::Drop { .. }
            | Statement::DropFunction(_)
            | Statement::DropDomain(_)
            | Statement::DropProcedure { .. }
            | Statement::DropPolicy(_)
            | Statement::DropRule(_)
            | Statement::DropTrigger(_)
            | Statement::DropOperator(_)
            | Statement::DropOperatorFamily(_)
            | Statement::DropOperatorClass(_)
            | Statement::RenameTable(_)
    )
}

/// The variant name of `statement` for a reason (`Statement::Assert` gives `Assert`).
// frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
fn variant_name(statement: &Statement) -> String {
    let debug = format!("{statement:?}");
    debug
        .split(|c: char| !c.is_alphanumeric())
        .next()
        .unwrap_or("unknown")
        .to_owned()
}

/// The last part of `name`, lower-cased unless quoted; `None` for a computed part.
// frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
fn last_part(name: &ObjectName) -> Option<String> {
    match name.0.last()? {
        ObjectNamePart::Identifier(i) => Some(ident_text(i)),
        ObjectNamePart::Function(_) => None,
    }
}

/// `schema.table` as written, unquoted parts lower-cased (the engines fold or ignore their case).
// frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
fn qualified(name: &ObjectName) -> String {
    name.0
        .iter()
        .map(|p| match p {
            ObjectNamePart::Identifier(i) => ident_text(i),
            ObjectNamePart::Function(f) => format!("{}(..)", ident_text(&f.name)),
        })
        .collect::<Vec<_>>()
        .join(".")
}

// frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
fn ident_text(ident: &sqlparser::ast::Ident) -> String {
    if ident.quote_style.is_some() {
        ident.value.clone()
    } else {
        ident.value.to_ascii_lowercase()
    }
}
