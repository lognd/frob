+++
id = "01M3AXSDAB3SHGCYQD83XK4H4V"
title = "SYSDESIGN retry-without-process-budget"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M3AXSDACKS00T3E853M1J0DR"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:42:23Z"
aliases = ["T-6475"]
labels = ["v1-cluster:B1", "area:grimble", "triage:accepted", "milestone:0.538.0", "no-story"]
scope = ["src/frob/strata/_retry_budget.py (new)", "tests/fixtures/sysdesign/sysdesign302/**"]

[[acceptance]]
text = "Fire and clean examples pass"
bound = false
+++

A rule in the shipped sysdesign pack, in GRL: per-call retry limits with no process-wide retry budget. It is a hint unless it rests on facts.

Why this text is new: D51: family and slug, not a number. D54: guesses hint. Old Python files are gone. Decided in D51, D54, D57 (docs/design/shared/open-points-2026-12/03-language.md#d51, #d54, #d57). The old text stands in the history of this ticket.
