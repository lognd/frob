+++
id = "01MB8FZJG5F4YKN2QPEFT5P96Y"
title = "Index::open schema reset: keep SQL effects as resolvable as before the COH002 split"
type = "chore"
category = "done"
outcome = "done"
priority = "medium"
points = 2
reporter = "lognd"
created = "2027-01-01T11:25:53Z"
updated = "2027-01-01T12:12:26Z"
labels = ["no-story", "standalone"]
scope = ["crates/frob-ledger/src/index.rs", "changelog.d/*.md"]

[[acceptance]]
text = "Given the COH002 split of Index::open, When frob check runs, Then index.rs has no new CAP001, COH001 or COH002 finding"
bound = true
+++

## Start here

Index::open in crates/frob-ledger/src/index.rs: the helpers schema_is_stale and reset_stale_schema take a typed rusqlite Connection, so the checker now reads their PRAGMA and DROP SQL as db.admin and opaque-value uses that the inline untyped receiver in open() never reported. Make the schema reset decision a pure function that returns the statements and keep the execute calls in open().

Standalone: follow-up to the COH002 split of Index::open, found by CI frob check
