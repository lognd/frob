+++
id = "01M9PV60KDTKRXX48V4ZFPG874"
title = "A database in a file is a file: `fs.read` and `fs.write` on its path"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MAGAR0M8AB7HZV8EJHJJ1EHH"
reporter = "lognd"
created = "2026-12-13T04:39:37Z"
updated = "2026-12-25T14:48:45Z"

[[acceptance]]
text = "The first three lines of the output in D63 are a test"
bound = false

[[acceptance]]
text = "Whether a call only reads the row says, in Python `?mode=ro` only together with `uri=True`"
bound = false

[[acceptance]]
text = "`:memory:` is nothing, `-journal`, `-wal` and `-shm` belong to the file"
bound = false

[[acceptance]]
text = "`ATTACH`, `VACUUM INTO`, `COPY ... TO` and `read_csv('x')` are effects on the file they name, and with a web address `net.connect`"
bound = false

[[acceptance]]
text = "SQL rules and `never` still see each statement, and `db.admin` needs its own line"
bound = false

[[acceptance]]
text = "The short form holds only for tables that no entity names, and once one does, a permission on the file does not cover the call and the file lines are CAP002"
bound = false

[[acceptance]]
text = "`code.interact` is `code.eval`"
bound = false
+++

Rows for sqlite3, aiosqlite, apsw, shelve and dbm in Python, `node:sqlite` and better-sqlite3, Go, `jdbc:sqlite:`, DuckDB and LMDB. See D63.

Why this text is new: D63. Decided in D52, D53 (docs/design/shared/open-points-2026-12/03-language.md#d52, #d53). The old text stands in the history of this ticket.
