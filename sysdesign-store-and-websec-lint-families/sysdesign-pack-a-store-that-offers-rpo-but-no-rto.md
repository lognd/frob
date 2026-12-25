+++
id = "01M3AXSD7M5PEVKRH6277ZBPRY"
title = "sysdesign pack: a store that offers `rpo` but no `rto`"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M3AXSDACKS00T3E853M1J0DR"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:44:11Z"
aliases = ["T-6388"]
labels = ["v1-cluster:B1", "area:grimble", "triage:accepted", "milestone:0.538.0", "no-story"]
scope = ["src/frob/sysdesign/_data_tier.py", "tests/fixtures/sysdesign/sysdesign504/**"]

[[acceptance]]
text = "It fires on a critical store with `offers rpo` only, and is silent with both"
bound = false
+++

A rule in the shipped `sysdesign` pack over the store's `offers`; no `rto` grammar of its own, no v1 paths.

Why this text is new: store_prop words were dropped; distributed-stacks.md makes this a pack rule over `offers`. Decided in D53, D57 (docs/design/shared/open-points-2026-12/03-language.md#d53, #d57). The old text stands in the history of this ticket.
