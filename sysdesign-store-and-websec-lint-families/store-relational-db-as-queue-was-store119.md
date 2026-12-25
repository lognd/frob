+++
id = "01M3AXSD96Z5HQ62F3H02R275A"
title = "STORE relational-db-as-queue (was STORE119)"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M3AXSD9STSFC2MR8M369JNE8"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:41:36Z"
aliases = ["T-6438"]
labels = ["milestone:0.538.0", "v1-cluster:B1", "area:grimble", "triage:accepted", "no-story"]
scope = ["src/frob/store/_relational.py", "tests/fixtures/store/store119-relational-db-as-queue/**"]

[[links]]
kind = "blocked-by"
target = "01M3AXSD8EJE4SFMVFJJF41NMA"

[[acceptance]]
text = "A polling SELECT of pending jobs gives a hint"
bound = false

[[acceptance]]
text = "A single query gives nothing"
bound = false
+++

GRL rule over Effect db.query inside a Loop on job-like names; resting on names, it is a hint.

Why this text is new: Slug naming, GRL rule, guesses hint; v1 paths are dead. Decided in D51, D54, D52 (docs/design/shared/open-points-2026-12/03-language.md#d51, #d54, #d52). The old text stands in the history of this ticket.
