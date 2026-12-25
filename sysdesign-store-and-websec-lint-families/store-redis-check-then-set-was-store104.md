+++
id = "01M3AXSD83ZFE9WM3YHBZ8MG5A"
title = "STORE redis-check-then-set (was STORE104)"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M3AXSD9STSFC2MR8M369JNE8"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:45:15Z"
aliases = ["T-6403"]
labels = ["milestone:0.538.0", "v1-cluster:B1", "area:grimble", "triage:accepted", "no-story"]
scope = ["src/frob/store/_redis.py", "tests/fixtures/store/store104-redis-check-then-set/**"]

[[acceptance]]
text = "Fires on the two-call shape"
bound = false

[[acceptance]]
text = "`set(nx=True)` is clean"
bound = false
+++

Pack rule over `cache.read` get then conditional `cache.write` set on one key in one function, without NX.

Why this text is new: `Effect` carries op and key from the client row; the detector is a GRL rule. Decided in D52,D53 (docs/design/shared/open-points-2026-12/03-language.md#d52, #d53). The old text stands in the history of this ticket.
