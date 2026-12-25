+++
id = "01M3AXSD9EW9APAZ5R3870VBCF"
title = "SYSDESIGN fresh-timeout-per-hop"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M3AXSDACKS00T3E853M1J0DR"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:44:23Z"
aliases = ["T-6446"]
labels = ["v1-cluster:B1", "area:grimble", "triage:accepted", "milestone:0.538.0", "no-story"]
scope = ["src/frob/strata/_deadline_propagation.py (new)", "tests/fixtures/sysdesign/sysdesign301/**"]

[[acceptance]]
text = "Fire and clean examples pass"
bound = false
+++

A rule in the shipped sysdesign pack: in a request handler an outbound call sets a fixed timeout not derived from the inbound deadline. Hint unless it rests on facts.

Why this text is new: D51: family and slug. D52: handler means Entry of kind api. D54: guesses hint. Decided in D51, D54, D52, D57 (docs/design/shared/open-points-2026-12/03-language.md#d51, #d54, #d52, #d57). The old text stands in the history of this ticket.
