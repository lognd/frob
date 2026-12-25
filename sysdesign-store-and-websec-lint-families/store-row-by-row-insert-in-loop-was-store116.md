+++
id = "01M3AXSDB8D4EWCTCGD09CJ83S"
title = "STORE row-by-row-insert-in-loop (was STORE116)"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M3AXSD9STSFC2MR8M369JNE8"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:41:37Z"
aliases = ["T-6504"]
labels = ["milestone:0.538.0", "v1-cluster:B1", "area:grimble", "triage:accepted", "no-story"]
scope = ["src/frob/store/_timeseries.py", "tests/fixtures/store/store116-timeseries-row-insert-loop/**"]

[[acceptance]]
text = "Fires on the per-row loop fixture, clean on a batched write"
bound = false
+++

GRL rule: a single-row write Effect of a column or time-series store inside a Loop; the engine comes from the library row.

Why this text is new: Slug naming and Effect rows replace a Python collector and relevance gate. Decided in D51, D52, D53 (docs/design/shared/open-points-2026-12/03-language.md#d51, #d52, #d53). The old text stands in the history of this ticket.
