+++
id = "01M3AXSD9FK5XEWCXJRP89AFAT"
title = 'STORE "search-index-is-the-only-copy": a search index that nothing else can rebuild'
type = "task"
category = "todo"
priority = "low"
points = 3
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:49:06Z"
aliases = ["T-6447"]
labels = ["milestone:0.538.0", "v1-cluster:B1", "area:grimble", "triage:accepted", "no-story"]
scope = ["src/frob/store/_strata_mismatch.py", "tests/fixtures/store/store305-search-as-source-of-truth/**"]

[[links]]
kind = "blocked-by"
target = "01M3AXSD8EJE4SFMVFJJF41NMA"

[[links]]
kind = "blocked-by"
target = "01M3AXSD9RZ5GY6YQ2MDV558BD"

[[links]]
kind = "blocked-by"
target = "01MAPTANRYY3ZMZ7HN3DTYVWEB"

[[acceptance]]
text = "An entity that only Elasticsearch holds fires; one that also stands in a database is clean"
bound = false
+++

Fires when an entity is written only to a product whose `[[engine]]` row says it keeps a search index. Add `search` to what an engine keeps. Needs L10 (~DTYVWEB).

Why this text is new: D53: writers come from entities and flows, the product from the client row. Decided in D53, D01, D51 (docs/design/shared/open-points-2026-12/03-language.md#d53, #d51; docs/design/grimble/review-2026-12/01-decisions.md#d01). The old text stands in the history of this ticket.
