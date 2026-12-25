+++
id = "01M3AXSDBA0K29RPNWT7GQ564A"
title = "STORE relational-blob-insert (was STORE120)"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M3AXSD9STSFC2MR8M369JNE8"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:44:15Z"
aliases = ["T-6506"]
labels = ["milestone:0.538.0", "v1-cluster:B1", "area:grimble", "triage:accepted", "no-story"]
scope = ["src/frob/store/_relational.py", "tests/fixtures/store/store120-relational-blob-insert/**"]

[[acceptance]]
text = "Fires on upload to INSERT, silent when a key is stored"
bound = false
+++

Pack rule: a file or upload read that `feeds` a `db.exec` insert or update, within one function.

Why this text is new: The flow from file read to query argument is the word `feeds`. Decided in D52,D57 (docs/design/shared/open-points-2026-12/03-language.md#d52, #d57). The old text stands in the history of this ticket.
