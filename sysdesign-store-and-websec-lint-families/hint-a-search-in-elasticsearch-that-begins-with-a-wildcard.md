+++
id = "01M3AXSD82ZY6JCHWF37RY1H0E"
title = "Hint: a search in Elasticsearch that begins with a wildcard"
type = "task"
category = "todo"
priority = "low"
points = 1
parent = "01M3AXSD9STSFC2MR8M369JNE8"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:44:18Z"
aliases = ["T-6402"]
labels = ["milestone:0.538.0", "v1-cluster:B1", "area:grimble", "triage:accepted", "no-story"]
scope = ["src/frob/store/_elasticsearch.py", "tests/fixtures/store/store113-es-leading-wildcard/**"]

[[links]]
kind = "blocked-by"
target = "01M3AXSD8EJE4SFMVFJJF41NMA"

[[acceptance]]
text = "A wildcard value that begins with `*` or `?` is found in Python and TypeScript"
bound = false

[[acceptance]]
text = "It is a hint"
bound = false

[[acceptance]]
text = "The source stands in the rule"
bound = false
+++

Elastic's page advises against it. The keys of the search body are read as `Key`s.

Why this text is new: D59. Decided in D52,D54,D57 (docs/design/shared/open-points-2026-12/03-language.md#d52, #d54, #d57). The old text stands in the history of this ticket.
