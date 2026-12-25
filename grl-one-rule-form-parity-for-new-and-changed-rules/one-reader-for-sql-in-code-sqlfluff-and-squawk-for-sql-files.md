+++
id = "01MAPTARCPX9AXCW4Q5YWJN5RY"
title = "One reader for SQL in code; sqlfluff and squawk for `.sql` files"
type = "story"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTG0Z0TQGK3SN8VW9HXGT"
reporter = "lognd"
created = "2026-12-25T14:40:26Z"
updated = "2026-12-25T14:40:26Z"
idempotency_key = "open-2026-12-L17"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/gob-symbols/**", "crates/grimble-bind/src/caps/db.rs", "crates/grimble-bind/src/infra_sql.rs", "packs/grimble-websec/rules/sql/**", "crates/gob-check/src/tools/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT9FBZMJEFT3B9TG9GAAN5"

[[links]]
kind = "blocked-by"
target = "01MAPTA3Z251ASGVCMYYBCD8HT"

[[links]]
kind = "blocked-by"
target = "01MAPTAA29EW9E6TASSKZ89MH0"

[[acceptance]]
text = "SQL111 of D59 fires on a WHERE that undoes a LEFT JOIN and is silent when the condition stands in ON"
bound = false

[[acceptance]]
text = "SEC141 of D59, shipped switched off and only for PostgreSQL that a browser asks directly: CREATE TABLE without ENABLE ROW LEVEL SECURITY in a later statement is found, and so is a later DISABLE. Only what runs forwards counts: no `*.down.sql`, nothing behind `-- +goose Down` or `-- migrate:down`"
bound = false

[[acceptance]]
text = "A statement put together at run time is one `opaque-value` and speaks for all SQL rules"
bound = false

[[acceptance]]
text = "Of the ten ideas of 6M7AGD4 one is a rule (SQL111), two are hints (SQL112, and SQL108: an answer for a request without an end, which also takes rows for document and graph stores), and the ticket says for each of the others what answers it"
bound = false

[[acceptance]]
text = "The row of a client for another query language says which words write (`writes_when`); a Cypher text without one of them only reads"
bound = false

[[acceptance]]
text = "sqlfluff and squawk are `[[check.tool]]` with a planted mistake each, and no rule of ours repeats one of theirs"
bound = false

[[acceptance]]
text = "PostgreSQL, MySQL and SQLite have a fixture each; another dialect is `opaque-value`. Where no row says which product it is, a statement is judged only when the three read it alike"
bound = false

[[acceptance]]
text = "The reader of patterns for SQL holds what page 07 says: every clause is named, `$$$rest` stands for all others, capitals, quotes, `AS`, `ONLY` and the default schema do not count; the blocks of the pages with SQL load"
bound = false
+++

A literal statement in a driver call is parsed once, in the dialect of the driver's row, and permissions, STORE rules and SQL rules read this one piece. Each statement of a `.sql` file is an `Effect` too, in the order of the numbers in the file names, so 10 comes after 2. No plug-in for sqlfluff is written, and no rule reads the schema.

Words: sql, writes_when.

Rules: SQL101 SQL102 SQL103 SQL104 SQL111 SEC141.

Decided in D59 (docs/design/shared/open-points-2026-12/03-language.md#d59). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key L17.

no-story: the story behind it is the decision page; this ticket builds one part of it.
