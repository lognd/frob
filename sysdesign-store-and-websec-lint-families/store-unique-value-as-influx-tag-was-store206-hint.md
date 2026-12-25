+++
id = "01M3AXSD9J64T4YEMYAFFVW7WX"
title = "STORE unique-value-as-influx-tag (was STORE206): hint"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M3AXSD9N6EMFMTKASSQETY9D"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:45:56Z"
aliases = ["T-6450"]
labels = ["milestone:0.538.0", "v1-cluster:B1", "area:grimble", "triage:accepted", "no-story"]
scope = ["src/frob/store/_timeseries.py", "tests/fixtures/store/store206-influx-high-cardinality-tag/**"]

[[acceptance]]
text = "Fire and clean examples pass"
bound = false
+++

GRL `hint` in the shipped sysdesign pack: a value named like an id, uuid, timestamp or hash goes into `.tag()`.

Why this text is new: A rule resting on a variable name may only hint in a pack (PACK005). Decided in D51, D54 (docs/design/shared/open-points-2026-12/03-language.md#d51, #d54). The old text stands in the history of this ticket.
