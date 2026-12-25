+++
id = "01M3AXSD8N81PG0ZGT53YDZ31V"
title = "STORE recursive-cte-in-loop (was STORE121)"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M3AXSD9STSFC2MR8M369JNE8"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:42:24Z"
aliases = ["T-6421"]
labels = ["milestone:0.538.0", "v1-cluster:B1", "area:grimble", "triage:accepted", "no-story"]
scope = ["src/frob/store/_relational.py", "tests/fixtures/store/store121-relational-recursive-cte-loop/**"]

[[acceptance]]
text = "Fires in the loop, silent on one call"
bound = false
+++

Pack rule over `db.query` with WITH RECURSIVE inside a `Loop` that feeds its depth parameter.

Why this text is new: The SQL reader and `Loop`/`feeds` give this; no Python detector. Decided in D52,D59,D57 (docs/design/shared/open-points-2026-12/03-language.md#d52, #d59, #d57). The old text stands in the history of this ticket.
