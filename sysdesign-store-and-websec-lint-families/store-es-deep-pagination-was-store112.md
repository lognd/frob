+++
id = "01M3AXSD8F53T8AV3AAY5YVZ5R"
title = "STORE es-deep-pagination (was STORE112)"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M3AXSD9STSFC2MR8M369JNE8"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:48:36Z"
aliases = ["T-6415"]
labels = ["milestone:0.538.0", "v1-cluster:B1", "area:grimble", "triage:accepted", "no-story"]
scope = ["src/frob/store/_elasticsearch.py", "tests/fixtures/store/store112-es-deep-pagination/**"]

[[acceptance]]
text = "Fires on a literal case"
bound = false

[[acceptance]]
text = "A computed page number is not reported"
bound = false
+++

Pack rule over the search `Effect` with literal from+size above 10000.

Why this text is new: Client rows and `Effect` replace the Python module; there are no static, config or dynamic tiers. Decided in D52,D57,D51 (docs/design/shared/open-points-2026-12/03-language.md#d52, #d57, #d51). The old text stands in the history of this ticket.
