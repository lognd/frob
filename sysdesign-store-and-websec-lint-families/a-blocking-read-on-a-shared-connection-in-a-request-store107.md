+++
id = "01M3AXSD9PXH34SF9M9D71CSNJ"
title = "A blocking read on a shared connection, in a request (STORE107)"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M3AXSD9N6EMFMTKASSQETY9D"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:45:31Z"
aliases = ["T-6454"]
labels = ["milestone:0.538.0", "v1-cluster:B1", "area:grimble", "triage:accepted", "no-story"]
scope = ["src/frob/store/_redis.py", "tests/fixtures/store/store204-redis-blocking-on-shared-conn/**"]

[[links]]
kind = "blocked-by"
target = "01M3AXSD8EJE4SFMVFJJF41NMA"

[[acceptance]]
text = "Both examples of D64 hold"
bound = false

[[acceptance]]
text = "A client made inside the handler, with `new Redis()` or `duplicate()`, is silent"
bound = false

[[acceptance]]
text = "One made at the top of the file fires, also when only blocking calls use it, because the next request waits as well"
bound = false

[[acceptance]]
text = "`shown/blocking_pop.mjs` in the pack shows that a `get` waits"
bound = false
+++

The rule of D64, word for word, with the test that shows the damage. It names ioredis only: redis-py has a pool and shows no damage.

Why this text is new: D64. Decided in D51, D52, D57 (docs/design/shared/open-points-2026-12/03-language.md#d51, #d52, #d57). The old text stands in the history of this ticket.
