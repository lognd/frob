+++
id = "01M3AXSD8JD64V94CNYSRJKZF4"
title = "STORE redis-keys-command (was STORE101)"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M3AXSD9STSFC2MR8M369JNE8"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:47:44Z"
aliases = ["T-6418"]
labels = ["milestone:0.538.0", "v1-cluster:B1", "area:grimble", "triage:accepted", "no-story"]
scope = ["src/frob/store/_redis.py", "tests/fixtures/store/store101-redis-keys/**"]

[[acceptance]]
text = "Fires on both clients"
bound = false

[[acceptance]]
text = "A dict's `.keys()` is clean"
bound = false
+++

Pack rule: `forbid c.function in "redis.Redis.keys", "ioredis.Redis.keys"`, plus client rows.

Why this text is new: A shipped rule is wrong today; D54 forbids a report that rests on a bare name. Decided in D54,D52,D57 (docs/design/shared/open-points-2026-12/03-language.md#d54, #d52, #d57). The old text stands in the history of this ticket.
