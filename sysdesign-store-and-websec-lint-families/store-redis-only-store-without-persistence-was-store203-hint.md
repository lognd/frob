+++
id = "01M3AXSDANMPFY9P9T3JBEEJ2B"
title = "STORE redis-only-store-without-persistence (was STORE203): hint"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M3AXSD9N6EMFMTKASSQETY9D"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:46:28Z"
aliases = ["T-6485"]
labels = ["milestone:0.538.0", "v1-cluster:B1", "area:grimble", "triage:accepted", "no-story"]
scope = ["src/frob/store/_redis.py", "tests/fixtures/store/store203-redis-no-persistence-config/**"]

[[acceptance]]
text = "Fire and clean examples pass"
bound = false
+++

GRL `hint` in the shipped sysdesign pack: Redis holds an entity and its config sets neither appendonly nor save.

Why this text is new: The product comes from the client row and settings from config keys; 'only writer of important data' is a guess. Decided in D51, D53, D54 (docs/design/shared/open-points-2026-12/03-language.md#d51, #d53, #d54). The old text stands in the history of this ticket.
