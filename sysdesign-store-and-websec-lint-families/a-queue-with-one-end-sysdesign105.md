+++
id = "01M3AXSD8DZ00FF6VS1FFP9JWP"
title = "A queue with one end (SYSDESIGN105)"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M3AXSDACKS00T3E853M1J0DR"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:45:55Z"
aliases = ["T-6413"]
labels = ["v1-cluster:B1", "area:grimble", "triage:accepted", "milestone:0.538.0", "no-story"]
scope = ["src/frob/sysdesign/_data_tier.py", "tests/fixtures/sysdesign/sysdesign504/**"]

[[acceptance]]
text = "A queue that nobody reads, and one that nobody fills, fires"
bound = false

[[acceptance]]
text = "A relay outside of the repository is a node of `kind external` with its flow, and then the rule is silent"
bound = false
+++

The rule of D53, word for word, in the pack `sysdesign`. No mark such as `outbox_for`: that a message must not get lost is asked by PLAN060.

Why this text is new: D53. Decided in D53, D57 (docs/design/shared/open-points-2026-12/03-language.md#d53, #d57). The old text stands in the history of this ticket.
