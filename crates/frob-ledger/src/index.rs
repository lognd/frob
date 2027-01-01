//! The SQLite index: every query verb reads this, never the ledger files.
//!
//! One database per worktree (`.frob/tickets.sqlite`, WAL), keyed by an
//! opaque key the ledger derives from the ledger ref's tickets tree id. When
//! the stored key differs from the ledger's, the index is rebuilt from the
//! ticket documents. The database is a pure cache: deleting it is always safe.

use gob_path::Shown;
use std::collections::BTreeMap;
use std::path::Path;
use std::str::FromStr;

use rusqlite::{Connection, OptionalExtension, params};
use schemars::JsonSchema;
use serde::Serialize;

use crate::error::{Candidate, LedgerError, Result};
use crate::id::{TicketId, compute_handles, display_handle};
use crate::links::{Edge, edges_of};
use crate::model::{Category, Class, LinkKind, Outcome, Priority, Stamp, Ticket, TicketType};

/// Schema version; a mismatch drops and recreates every table.
pub const INDEX_FORMAT: i64 = 3;

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS meta (k TEXT PRIMARY KEY, v TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS tickets (
    id TEXT PRIMARY KEY,
    handle TEXT NOT NULL DEFAULT '',
    title TEXT NOT NULL,
    type TEXT NOT NULL,
    category TEXT NOT NULL,
    outcome TEXT,
    priority TEXT NOT NULL,
    class TEXT NOT NULL DEFAULT 'standard',
    due TEXT,
    points INTEGER,
    parent TEXT,
    created TEXT NOT NULL,
    updated TEXT NOT NULL,
    blocked INTEGER NOT NULL DEFAULT 0,
    idem_key TEXT,
    crates TEXT NOT NULL DEFAULT '',
    products TEXT NOT NULL DEFAULT '',
    doc TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS tickets_category ON tickets(category);
CREATE INDEX IF NOT EXISTS tickets_parent ON tickets(parent);
CREATE INDEX IF NOT EXISTS tickets_idem ON tickets(idem_key);
CREATE TABLE IF NOT EXISTS links (src TEXT NOT NULL, kind TEXT NOT NULL, dst TEXT NOT NULL);
CREATE INDEX IF NOT EXISTS links_src ON links(src);
CREATE INDEX IF NOT EXISTS links_dst ON links(dst);
CREATE TABLE IF NOT EXISTS labels (id TEXT NOT NULL, label TEXT NOT NULL);
CREATE INDEX IF NOT EXISTS labels_label ON labels(label);
CREATE TABLE IF NOT EXISTS aliases (id TEXT NOT NULL, alias TEXT NOT NULL);
CREATE INDEX IF NOT EXISTS aliases_alias ON aliases(alias);
CREATE VIEW IF NOT EXISTS blockers AS
    SELECT dst AS blocker, src AS blocked FROM links WHERE kind = 'blocked-by'
    UNION
    SELECT src AS blocker, dst AS blocked FROM links WHERE kind = 'blocks';
";

/// Stamps the index schema version; must equal [`INDEX_FORMAT`] (a test pins it).
const SET_USER_VERSION: &str = "PRAGMA user_version = 3;";

/// Every statement that empties the index for a rebuild: one literal per table.
const CLEAR_TABLES: [&str; 4] = [
    "DELETE FROM tickets",
    "DELETE FROM links",
    "DELETE FROM labels",
    "DELETE FROM aliases",
];

/// Every statement that drops one ticket's child rows before it is re-inserted.
const DELETE_CHILD_ROWS: [&str; 3] = [
    "DELETE FROM links WHERE src = ?1",
    "DELETE FROM labels WHERE id = ?1",
    "DELETE FROM aliases WHERE id = ?1",
];

const DROP: &str = "
DROP VIEW IF EXISTS blockers;
DROP TABLE IF EXISTS meta; DROP TABLE IF EXISTS tickets; DROP TABLE IF EXISTS links;
DROP TABLE IF EXISTS labels; DROP TABLE IF EXISTS aliases;
";

/// The one-line view of a ticket used by `list`, `doable` and `show`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Summary {
    /// Full ULID.
    pub id: TicketId,
    /// Human handle with its `~`.
    pub handle: String,
    /// Title.
    pub title: String,
    /// Ticket type.
    #[serde(rename = "type")]
    pub ty: TicketType,
    /// Workflow category.
    pub category: Category,
    /// Outcome, when done.
    pub outcome: Option<Outcome>,
    /// Priority.
    pub priority: Priority,
    /// Class of service (`standard` unless set).
    pub class: Class,
    /// Due date, when set.
    pub due: Option<Stamp>,
    /// Story points.
    pub points: Option<u8>,
    /// Parent ticket.
    pub parent: Option<TicketId>,
    /// Creation time.
    pub created: Stamp,
    /// Time of the latest event.
    pub updated: Stamp,
    /// True while any blocker is not done (derived).
    pub blocked: bool,
    /// Crates named by the scope globs (derived).
    pub crates: Vec<String>,
    /// Products those crates belong to (derived).
    pub products: Vec<String>,
}

/// Filters for [`Index::list`]; all given filters must match.
#[derive(Debug, Clone, Default)]
pub struct ListFilter {
    /// Only this category.
    pub category: Option<Category>,
    /// Only this type.
    pub ty: Option<TicketType>,
    /// Only children of this ticket.
    pub parent: Option<TicketId>,
    /// Only tickets carrying this label.
    pub label: Option<String>,
    /// Only blocked (`true`) or unblocked (`false`) tickets.
    pub blocked: Option<bool>,
    /// Only tickets whose scope touches this crate.
    pub krate: Option<String>,
    /// Only tickets whose scope touches a crate of this product.
    pub product: Option<String>,
    /// Only tickets whose title or body contains this text, ignoring case.
    pub text: Option<String>,
}

/// The SQLite-backed index of one worktree.
pub struct Index {
    conn: Connection,
}

impl std::fmt::Debug for Index {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Index").finish_non_exhaustive()
    }
}

fn conv<T: FromStr>(idx: usize, text: &str) -> rusqlite::Result<T>
where
    T::Err: std::error::Error + Send + Sync + 'static,
{
    text.parse().map_err(|e| {
        rusqlite::Error::FromSqlConversionFailure(idx, rusqlite::types::Type::Text, Box::new(e))
    })
}

/// One ticket summary by id (`?1`); a whole literal so the model can read the table it touches.
// frob:ticket 01MAG0S0H30MC18TT4WKSC7SVQ
const SUMMARY_BY_ID_SQL: &str = "SELECT id, handle, title, type, category, outcome, priority, points, parent, created, updated, blocked, class, due, crates, products FROM tickets WHERE id = ?1";

/// Summaries matching every given filter, oldest first. A NULL parameter drops its filter:
/// `?1` category, `?2` type, `?3` parent, `?4` label, `?5` blocked (0 or 1), `?6` crate,
/// `?7` product, `?8` text. A whole literal so the model can read the tables it touches.
// frob:ticket 01MAG0S0H30MC18TT4WKSC7SVQ
const LIST_SQL: &str = "SELECT id, handle, title, type, category, outcome, priority, points, parent, created, updated, blocked, class, due, crates, products FROM tickets WHERE (?1 IS NULL OR category = ?1) AND (?2 IS NULL OR type = ?2) AND (?3 IS NULL OR parent = ?3) AND (?4 IS NULL OR id IN (SELECT id FROM labels WHERE label = ?4)) AND (?5 IS NULL OR blocked = ?5) AND (?6 IS NULL OR instr(',' || crates || ',', ',' || ?6 || ',') > 0) AND (?7 IS NULL OR instr(',' || products || ',', ',' || ?7 || ',') > 0) AND (?8 IS NULL OR instr(lower(title), lower(?8)) > 0 OR instr(lower(json_extract(doc, '$.body')), lower(?8)) > 0) ORDER BY id";

fn summary_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<Summary> {
    let outcome: Option<String> = r.get(5)?;
    let parent: Option<String> = r.get(8)?;
    let points: Option<i64> = r.get(7)?;
    Ok(Summary {
        id: conv(0, &r.get::<_, String>(0)?)?,
        handle: display_handle(&r.get::<_, String>(1)?),
        title: r.get(2)?,
        ty: conv(3, &r.get::<_, String>(3)?)?,
        category: conv(4, &r.get::<_, String>(4)?)?,
        outcome: outcome.map(|o| conv(5, &o)).transpose()?,
        priority: conv(6, &r.get::<_, String>(6)?)?,
        points: points.and_then(|p| u8::try_from(p).ok()),
        parent: parent.map(|p| conv(8, &p)).transpose()?,
        created: r.get::<_, String>(9)?.parse().map_err(|e: String| {
            rusqlite::Error::FromSqlConversionFailure(9, rusqlite::types::Type::Text, e.into())
        })?,
        updated: r.get::<_, String>(10)?.parse().map_err(|e: String| {
            rusqlite::Error::FromSqlConversionFailure(10, rusqlite::types::Type::Text, e.into())
        })?,
        blocked: r.get::<_, i64>(11)? != 0,
        class: conv(12, &r.get::<_, String>(12)?)?,
        due: r
            .get::<_, Option<String>>(13)?
            .map(|d| d.parse())
            .transpose()
            .map_err(|e: String| {
                rusqlite::Error::FromSqlConversionFailure(13, rusqlite::types::Type::Text, e.into())
            })?,
        crates: crate::org::split(&r.get::<_, String>(14)?),
        products: crate::org::split(&r.get::<_, String>(15)?),
    })
}

/// Whether the database was written by another index format.
// frob:ticket 01MB8AH2D68XEKWGDJ3KV9NR8N
fn schema_is_stale(conn: &Connection) -> Result<bool> {
    let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    Ok(version != INDEX_FORMAT)
}

/// Drop the tables of another index format and stamp the current one; a current database is left alone.
// frob:ticket 01MB8AH2D68XEKWGDJ3KV9NR8N
fn reset_stale_schema(conn: &Connection) -> Result<()> {
    if schema_is_stale(conn)? {
        tracing::info!(to = INDEX_FORMAT, "index schema reset");
        conn.execute_batch(DROP)?;
        conn.execute_batch(SET_USER_VERSION)?;
    }
    Ok(())
}

impl Index {
    /// Open (creating if needed) the index database at `path`.
    ///
    /// # Errors
    ///
    /// [`LedgerError::Io`] if the directory cannot be created, or a SQLite error.
    // frob:ticket 01MB8AH2D68XEKWGDJ3KV9NR8N
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let conn = Connection::open(path)?;
        conn.busy_timeout(std::time::Duration::from_secs(5))?;
        let _mode: String = conn.query_row("PRAGMA journal_mode=WAL", [], |r| r.get(0))?;
        conn.execute_batch("PRAGMA synchronous=NORMAL;")?;
        reset_stale_schema(&conn)?;
        conn.execute_batch(SCHEMA)?;
        tracing::debug!(path = %Shown::of(path), "index opened");
        Ok(Self { conn })
    }

    /// The key the index currently reflects, if any.
    ///
    /// # Errors
    ///
    /// A SQLite error.
    pub fn key(&self) -> Result<Option<String>> {
        Ok(self
            .conn
            .query_row("SELECT v FROM meta WHERE k = 'key'", [], |r| r.get(0))
            .optional()?)
    }

    /// Replace the whole index with `tickets`, recording `key`.
    ///
    /// # Errors
    ///
    /// A SQLite error; the old contents are kept on failure.
    pub fn rebuild(&mut self, key: &str, tickets: &[Ticket], min_len: usize) -> Result<()> {
        self.rebuild_if(None, key, tickets, min_len).map(|_| ())
    }

    /// [`Self::rebuild`], but only when the stored key still equals `expect_key` (`None` = no check).
    ///
    /// `tickets` were read from the tree `key` names, which takes a while; a concurrent writer may
    /// have moved the index forward meanwhile, and replacing its newer contents with these older
    /// ones would hand a later reader a stale ticket to plan an update from. Returns `false`, and
    /// changes nothing, when the stored key moved.
    ///
    /// # Errors
    ///
    /// A SQLite error; the old contents are kept on failure.
    pub fn rebuild_if(
        &mut self,
        expect_key: Option<Option<&str>>,
        key: &str,
        tickets: &[Ticket],
        min_len: usize,
    ) -> Result<bool> {
        let tx = self
            .conn
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        if let Some(want) = expect_key {
            let have: Option<String> = tx
                .query_row("SELECT v FROM meta WHERE k = 'key'", [], |r| r.get(0))
                .optional()?;
            if have.as_deref() != want {
                tracing::debug!(have = ?have, ?want, "index moved during a rebuild; rebuild skipped");
                return Ok(false);
            }
        }
        for sql in CLEAR_TABLES {
            tx.execute(sql, [])?;
        }
        for t in tickets {
            insert(&tx, t)?;
        }
        finish(&tx, key, min_len)?;
        tx.commit()?;
        tracing::info!(tickets = tickets.len(), key, "index rebuilt");
        Ok(true)
    }

    /// Upsert `tickets` if the index still reflects `expect_key`, then record `new_key`.
    ///
    /// Returns `false` (and changes nothing) when the stored key differs, so
    /// the next read rebuilds instead.
    ///
    /// # Errors
    ///
    /// A SQLite error.
    pub fn apply(
        &mut self,
        expect_key: &str,
        new_key: &str,
        tickets: &[Ticket],
        min_len: usize,
    ) -> Result<bool> {
        let tx = self
            .conn
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let have: Option<String> = tx
            .query_row("SELECT v FROM meta WHERE k = 'key'", [], |r| r.get(0))
            .optional()?;
        if have.as_deref() != Some(expect_key) {
            tracing::debug!(have = ?have, expect_key, "index stale; incremental update skipped");
            return Ok(false);
        }
        for t in tickets {
            let id = t.front.id.to_string();
            for sql in DELETE_CHILD_ROWS {
                tx.execute(sql, [&id])?;
            }
            insert(&tx, t)?;
        }
        finish(&tx, new_key, min_len)?;
        tx.commit()?;
        tracing::debug!(
            tickets = tickets.len(),
            new_key,
            "index updated incrementally"
        );
        Ok(true)
    }

    /// Delete `removed`, upsert `upserts` and record `new_key`, if the index still reflects `expect_key`.
    ///
    /// Returns `false` (and changes nothing) when the stored key differs, or when an upserted id
    /// is already indexed and not being removed (two files claiming one id), so the caller
    /// rebuilds in full instead.
    ///
    /// # Errors
    ///
    /// A SQLite error.
    pub fn patch(
        &mut self,
        expect_key: &str,
        new_key: &str,
        removed: &[TicketId],
        upserts: &[Ticket],
        min_len: usize,
    ) -> Result<bool> {
        let tx = self
            .conn
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let have: Option<String> = tx
            .query_row("SELECT v FROM meta WHERE k = 'key'", [], |r| r.get(0))
            .optional()?;
        if have.as_deref() != Some(expect_key) {
            tracing::debug!(have = ?have, expect_key, "index stale; patch skipped");
            return Ok(false);
        }
        for id in removed {
            delete_rows(&tx, &id.to_string())?;
        }
        let mut seen = std::collections::BTreeSet::new();
        for t in upserts {
            let id = t.front.id.to_string();
            let present: bool = tx.query_row(
                "SELECT EXISTS (SELECT 1 FROM tickets WHERE id = ?1)",
                [&id],
                |r| r.get(0),
            )?;
            if present || !seen.insert(id) {
                tracing::debug!(ticket = %t.front.id, "ticket id claimed twice; patch refused");
                return Ok(false);
            }
            insert(&tx, t)?;
        }
        finish(&tx, new_key, min_len)?;
        tx.commit()?;
        tracing::debug!(
            removed = removed.len(),
            upserted = upserts.len(),
            new_key,
            "index patched"
        );
        Ok(true)
    }

    /// The full ticket document of `id`.
    ///
    /// # Errors
    ///
    /// A SQLite error or a corrupt stored document.
    pub fn get(&self, id: TicketId) -> Result<Option<Ticket>> {
        let doc: Option<String> = self
            .conn
            .query_row(
                "SELECT doc FROM tickets WHERE id = ?1",
                [id.to_string()],
                |r| r.get(0),
            )
            .optional()?;
        doc.map(|d| {
            serde_json::from_str(&d).map_err(|e| LedgerError::malformed("index.doc", e.to_string()))
        })
        .transpose()
    }

    /// The write-scope globs of every ticket in `ids`, read in batches without loading whole documents.
    ///
    /// A ticket without scope globs maps to an empty list; an id the index does not hold is
    /// absent from the result. Equal to `get(id).front.scope` per id.
    ///
    /// # Errors
    ///
    /// A SQLite error or a corrupt stored scope.
    // frob:ticket 01M96DJK1MV847FY362DVNNMMG
    // frob:ticket 01MAG0S0H30MC18TT4WKSC7SVQ
    pub fn scopes(&self, ids: &[TicketId]) -> Result<BTreeMap<TicketId, Vec<String>>> {
        let mut out = BTreeMap::new();
        let mut stmt = self.conn.prepare_cached(
            "SELECT json_extract(doc, '$.front.scope') FROM tickets WHERE id = ?1",
        )?;
        for id in ids {
            let raw: Option<Option<String>> = stmt
                .query_row([id.to_string()], |r| r.get::<_, Option<String>>(0))
                .optional()?;
            let Some(raw) = raw else { continue };
            let scope = match raw {
                None => Vec::new(),
                Some(text) => serde_json::from_str(&text)
                    .map_err(|e| LedgerError::malformed("index.scope", e.to_string()))?,
            };
            out.insert(*id, scope);
        }
        Ok(out)
    }

    /// The one-line summary of `id`.
    ///
    /// # Errors
    ///
    /// A SQLite error.
    pub fn summary(&self, id: TicketId) -> Result<Option<Summary>> {
        Ok(self
            .conn
            .query_row(SUMMARY_BY_ID_SQL, [id.to_string()], summary_row)
            .optional()?)
    }

    /// Summaries matching `filter`, oldest first (ULID order).
    ///
    /// # Errors
    ///
    /// A SQLite error.
    // frob:ticket 01M9Q0TW0G10PXAJMP474Y3RQA
    // frob:ticket 01MAG0S0H30MC18TT4WKSC7SVQ
    pub fn list(&self, filter: &ListFilter) -> Result<Vec<Summary>> {
        let mut stmt = self.conn.prepare_cached(LIST_SQL)?;
        let rows = stmt.query_map(
            params![
                filter.category.map(|c| c.to_string()),
                filter.ty.map(|t| t.to_string()),
                filter.parent.map(|p| p.to_string()),
                filter.label,
                filter.blocked.map(i64::from),
                filter.krate,
                filter.product,
                filter.text,
            ],
            summary_row,
        )?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    /// Resolve a full ULID, a handle (`~suffix`, or the suffix typed without the `~`) or an alias
    /// to exactly one ticket. An alias wins over a bare suffix.
    ///
    /// # Errors
    ///
    /// [`LedgerError::NotFound`] or [`LedgerError::Ambiguous`] (listing every match).
    // frob:ticket 01M9NNF68N1CJADVY47G2BY1CZ
    pub fn resolve(&self, input: &str) -> Result<TicketId> {
        let input = input.trim();
        let not_found = || LedgerError::NotFound {
            input: input.to_owned(),
        };
        let matches: Vec<String> = if let Some(suffix) = input.strip_prefix('~') {
            self.ids_with_suffix(suffix)?
        } else if let Ok(id) = input.parse::<TicketId>() {
            self.ids_by_id(&id.to_string())?
        } else {
            let aliased = self.ids_by_alias(input)?;
            if aliased.is_empty() {
                self.ids_with_suffix(input)?
            } else {
                aliased
            }
        };
        match matches.as_slice() {
            [] => Err(not_found()),
            [one] => one.parse().map_err(|_| not_found()),
            many => {
                let mut candidates = Vec::new();
                for id in many {
                    let title: String = self.conn.query_row(
                        "SELECT title FROM tickets WHERE id = ?1",
                        [id],
                        |r| r.get(0),
                    )?;
                    candidates.push(Candidate {
                        id: id.clone(),
                        title,
                    });
                }
                Err(LedgerError::Ambiguous {
                    input: input.to_owned(),
                    candidates,
                })
            }
        }
    }

    /// The ids ending in `suffix` (any case); none unless it is non-empty and alphanumeric.
    // frob:ticket 01M9NNF68N1CJADVY47G2BY1CZ
    // frob:ticket 01MAG0S0H30MC18TT4WKSC7SVQ
    fn ids_with_suffix(&self, suffix: &str) -> Result<Vec<String>> {
        let suffix = suffix.to_ascii_uppercase();
        if suffix.is_empty() || !suffix.bytes().all(|b| b.is_ascii_alphanumeric()) {
            return Ok(Vec::new());
        }
        let mut stmt = self.conn.prepare_cached(
            "SELECT id FROM tickets WHERE substr(id, -length(?1)) = ?1 ORDER BY id",
        )?;
        id_column(&mut stmt, &suffix)
    }

    /// The id equal to `id`, as a list of zero or one.
    // frob:ticket 01MAG0S0H30MC18TT4WKSC7SVQ
    fn ids_by_id(&self, id: &str) -> Result<Vec<String>> {
        let mut stmt = self
            .conn
            .prepare_cached("SELECT id FROM tickets WHERE id = ?1")?;
        id_column(&mut stmt, id)
    }

    /// The ids carrying the alias `alias`.
    // frob:ticket 01MAG0S0H30MC18TT4WKSC7SVQ
    fn ids_by_alias(&self, alias: &str) -> Result<Vec<String>> {
        let mut stmt = self
            .conn
            .prepare_cached("SELECT id FROM aliases WHERE alias = ?1 GROUP BY id ORDER BY id")?;
        id_column(&mut stmt, alias)
    }

    /// Every ticket id, in ULID order.
    ///
    /// # Errors
    ///
    /// A SQLite error.
    pub fn all_ids(&self) -> Result<Vec<TicketId>> {
        let mut stmt = self
            .conn
            .prepare_cached("SELECT id FROM tickets ORDER BY id")?;
        let rows = stmt.query_map([], |r| conv::<TicketId>(0, &r.get::<_, String>(0)?))?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    /// Every stored link as a normalized edge (dangling targets included).
    ///
    /// # Errors
    ///
    /// A SQLite error.
    pub fn edges(&self) -> Result<Vec<Edge>> {
        let mut stmt = self
            .conn
            .prepare_cached("SELECT src, kind, dst FROM links")?;
        let rows = stmt.query_map([], |r| {
            let src: TicketId = conv(0, &r.get::<_, String>(0)?)?;
            let kind: LinkKind = conv(1, &r.get::<_, String>(1)?)?;
            let dst: TicketId = conv(2, &r.get::<_, String>(2)?)?;
            Ok(Edge::normalize(src, kind, dst))
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    /// Links stored on other tickets that point at `id`, spelled from `id`'s side.
    ///
    /// # Errors
    ///
    /// A SQLite error.
    pub fn incoming(&self, id: TicketId) -> Result<Vec<(LinkKind, TicketId)>> {
        let mut stmt = self
            .conn
            .prepare_cached("SELECT kind, src FROM links WHERE dst = ?1 ORDER BY src")?;
        let rows = stmt.query_map([id.to_string()], |r| {
            let kind: LinkKind = conv(0, &r.get::<_, String>(0)?)?;
            let src: TicketId = conv(1, &r.get::<_, String>(1)?)?;
            Ok((kind.inverse(), src))
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    /// The ticket that `new` created under `key`, if any.
    ///
    /// # Errors
    ///
    /// A SQLite error.
    pub fn find_by_key(&self, key: &str) -> Result<Option<TicketId>> {
        let id: Option<String> = self
            .conn
            .query_row("SELECT id FROM tickets WHERE idem_key = ?1", [key], |r| {
                r.get(0)
            })
            .optional()?;
        id.map(|s| s.parse().map_err(|_| LedgerError::malformed("index.id", s)))
            .transpose()
    }

    /// Number of indexed tickets.
    ///
    /// # Errors
    ///
    /// A SQLite error.
    pub fn count(&self) -> Result<usize> {
        let n: i64 = self
            .conn
            .query_row("SELECT count(*) FROM tickets", [], |r| r.get(0))?;
        Ok(usize::try_from(n).unwrap_or(0))
    }
}

/// The first column of every row `stmt` returns for `arg`, as ids.
// frob:ticket 01MAG0S0H30MC18TT4WKSC7SVQ
fn id_column(stmt: &mut rusqlite::CachedStatement<'_>, arg: &str) -> Result<Vec<String>> {
    let rows = stmt.query_map([arg], |r| r.get::<_, String>(0))?;
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

/// Remove every row of ticket `id` from the index tables.
// frob:ticket 01MAG0S0H30MC18TT4WKSC7SVQ
fn delete_rows(tx: &rusqlite::Transaction<'_>, id: &str) -> Result<()> {
    tx.execute("DELETE FROM tickets WHERE id = ?1", [id])?;
    tx.execute("DELETE FROM links WHERE src = ?1", [id])?;
    tx.execute("DELETE FROM labels WHERE id = ?1", [id])?;
    tx.execute("DELETE FROM aliases WHERE id = ?1", [id])?;
    Ok(())
}

fn insert(tx: &rusqlite::Transaction<'_>, t: &Ticket) -> Result<()> {
    let f = &t.front;
    let id = f.id.to_string();
    let crates = crate::org::crates_of(&f.scope);
    let products = crate::org::products_of(&crates);
    let doc =
        serde_json::to_string(t).map_err(|e| LedgerError::malformed("index.doc", e.to_string()))?;
    tx.prepare_cached(
        "INSERT OR REPLACE INTO tickets
         (id, title, type, category, outcome, priority, points, parent, created, updated, idem_key, doc, class, due, crates, products)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
    )?
    .execute(params![
        id,
        f.title,
        f.ty.as_str(),
        f.category.as_str(),
        f.outcome.map(Outcome::as_str),
        f.priority.as_str(),
        f.points.map(|p| i64::from(p.get())),
        f.parent.map(|p| p.to_string()),
        f.created.to_string(),
        f.updated.to_string(),
        f.idempotency_key,
        doc,
        f.class.as_str(),
        f.due.map(|d| d.to_string()),
        crate::org::join(&crates),
        crate::org::join(&products),
    ])?;
    let mut link = tx.prepare_cached("INSERT INTO links (src, kind, dst) VALUES (?1, ?2, ?3)")?;
    for l in &f.links {
        link.execute(params![id, l.kind.as_str(), l.target.to_string()])?;
    }
    let mut label = tx.prepare_cached("INSERT INTO labels (id, label) VALUES (?1, ?2)")?;
    for l in &f.labels {
        label.execute(params![id, l])?;
    }
    let mut alias = tx.prepare_cached("INSERT INTO aliases (id, alias) VALUES (?1, ?2)")?;
    for a in &f.aliases {
        alias.execute(params![id, a])?;
    }
    Ok(())
}

/// Recompute handles and the derived `blocked` flag, then record the key.
// frob:ticket 01MB6VFE572X00Z1AJ7DBQ1YPN
fn finish(tx: &rusqlite::Transaction<'_>, key: &str, min_len: usize) -> Result<()> {
    let ids = ticket_handles(tx)?;
    let parsed: Vec<TicketId> = ids.iter().filter_map(|(id, _)| id.parse().ok()).collect();
    let handles = compute_handles(&parsed, min_len);
    let mut set = tx.prepare_cached("UPDATE tickets SET handle = ?2 WHERE id = ?1")?;
    let changed = ids
        .iter()
        .zip(&handles)
        .filter(|((_, old), handle)| old != *handle);
    for ((id, _), handle) in changed {
        set.execute(params![id, handle])?;
    }
    tx.execute(
        "UPDATE tickets SET blocked = CASE
            WHEN category = 'done' THEN 0
            WHEN EXISTS (
                SELECT 1 FROM blockers b JOIN tickets x ON x.id = b.blocker
                WHERE b.blocked = tickets.id AND x.category <> 'done'
            ) THEN 1 ELSE 0 END",
        [],
    )?;
    tx.execute(
        "INSERT OR REPLACE INTO meta (k, v) VALUES ('key', ?1)",
        [key],
    )?;
    Ok(())
}

/// Every stored `(id, handle)` pair, ordered by id.
// frob:ticket 01MB6VFE572X00Z1AJ7DBQ1YPN
fn ticket_handles(tx: &rusqlite::Transaction<'_>) -> Result<Vec<(String, String)>> {
    let mut stmt = tx.prepare_cached("SELECT id, handle FROM tickets ORDER BY id")?;
    let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

/// Edges declared by `tickets`, for callers that build a graph without SQLite.
pub fn edges_of_all(tickets: &[Ticket]) -> Vec<Edge> {
    tickets.iter().flat_map(|t| edges_of(&t.front)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01MAG0S0H30MC18TT4WKSC7SVQ
    // frob:ticket 01MAG8D3DHNB1T28T3ASN08ZWA
    // frob:tests crates/frob-ledger/src/index.rs::SET_USER_VERSION
    #[test]
    fn the_literal_user_version_statement_names_the_index_format() {
        assert_eq!(
            SET_USER_VERSION,
            format!("PRAGMA user_version = {INDEX_FORMAT};")
        );
    }
}
