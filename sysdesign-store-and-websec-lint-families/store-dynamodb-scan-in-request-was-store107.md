+++
id = "01M3AXSD8V4QRHX1H7T1YB26XK"
title = "STORE dynamodb-scan-in-request (was STORE107)"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M3AXSD9STSFC2MR8M369JNE8"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:41:55Z"
aliases = ["T-6427"]
labels = ["milestone:0.538.0", "v1-cluster:B1", "area:grimble", "triage:accepted", "no-story"]
scope = ["src/frob/store/_dynamodb.py", "tests/fixtures/store/store107-dynamodb-scan-vs-query/**"]

[[links]]
kind = "blocked-by"
target = "01M3AXSD8EJE4SFMVFJJF41NMA"

[[acceptance]]
text = "Fires on a scan in a handler, clean on query and on a scan in a script"
bound = false
+++

GRL rule: a DynamoDB scan Effect (engine and op from the library row) on a path from an Entry of kind api.

Why this text is new: Request handler is an Entry; rows replace v1 detection code. Decided in D51, D52 (docs/design/shared/open-points-2026-12/03-language.md#d51, #d52). The old text stands in the history of this ticket.
