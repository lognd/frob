+++
id = "01M3AXSD9Y63ETVPHNP3V0WSN0"
title = "SYSDESIGN cache-fill-without-stampede-guard"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M3AXSDACKS00T3E853M1J0DR"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:42:21Z"
aliases = ["T-6462"]
labels = ["v1-cluster:B1", "area:grimble", "triage:accepted", "milestone:0.538.0", "no-story"]
scope = ["src/frob/strata/_stampede.py (new)", "tests/fixtures/sysdesign/sysdesign304/**"]

[[acceptance]]
text = "Fire and clean examples pass"
bound = false
+++

A sysdesign pack hint on cache read-recompute-write code without lock or single flight. No high-QPS mark and no stampede_guard word.

Why this text is new: D47/D51: no word for hot or high volume; the guard is a setting for a pack (stampede_guard dropped). Decided in D02, D28, D47, D51, D54 (docs/design/grimble/review-2026-12/01-decisions.md#d02, #d28, #d47; docs/design/shared/open-points-2026-12/03-language.md#d51, #d54). The old text stands in the history of this ticket.
