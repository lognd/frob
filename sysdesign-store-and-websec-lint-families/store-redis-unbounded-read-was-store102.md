+++
id = "01M3AXSD9VB1ZA53CHRAMFY9DS"
title = "STORE redis-unbounded-read (was STORE102)"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M3AXSD9STSFC2MR8M369JNE8"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:45:00Z"
aliases = ["T-6459"]
labels = ["milestone:0.538.0", "v1-cluster:B1", "area:grimble", "triage:accepted", "no-story"]
scope = ["src/frob/store/_redis.py", "tests/fixtures/store/store102-redis-unbounded-read/**"]

[[acceptance]]
text = "Each fires on a redis client"
bound = false

[[acceptance]]
text = "A same-named method of another type is clean"
bound = false
+++

Pack rule over `c.function` for smembers, hgetall and lrange 0..-1, in the sysdesign pack.

Why this text is new: Client calls are resolved by pack rows, not by a Python detector. Decided in D52,D57,D51 (docs/design/shared/open-points-2026-12/03-language.md#d52, #d57, #d51). The old text stands in the history of this ticket.
