+++
id = "01M3AXSD9XY3CDNN226J8GK72B"
title = "Hint: a path in a Cypher text without a longest length"
type = "task"
category = "todo"
priority = "low"
points = 1
parent = "01M3AXSD9STSFC2MR8M369JNE8"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:46:27Z"
aliases = ["T-6461"]
labels = ["milestone:0.538.0", "v1-cluster:B1", "area:grimble", "triage:accepted", "no-story"]
scope = ["src/frob/store/_neo4j.py", "tests/fixtures/store/store108-neo4j-unbounded-path/**"]

[[acceptance]]
text = "`[*]` and `[*2..]` are found, `[*..4]` is not"
bound = false

[[acceptance]]
text = "It is a hint"
bound = false
+++

`[*]` walks as far as the graph goes. The text of an `Effect` with the engine neo4j is looked at with a regular expression; there is no reader for Cypher.

Why this text is new: D59. Decided in D52,D57,D54 (docs/design/shared/open-points-2026-12/03-language.md#d52, #d57, #d54). The old text stands in the history of this ticket.
