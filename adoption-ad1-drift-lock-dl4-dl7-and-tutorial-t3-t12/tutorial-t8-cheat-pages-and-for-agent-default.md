+++
id = "01MA2PVXVENGD7QJAJVRCJ3019"
title = "tutorial T8: `cheat` pages and `--for agent` default"
type = "task"
category = "done"
outcome = "fixed"
priority = "medium"
points = 2
parent = "01MA2PT7PQM98J6R0K2MVTJABQ"
reporter = "lognd"
created = "2026-12-17T19:15:05Z"
updated = "2026-12-23T11:38:14Z"
idempotency_key = "e0-slice-T8"

[[links]]
kind = "blocked-by"
target = "01MA2PVT41V7W4YFDW6DNGVW4G"

[[acceptance]]
text = "Budget test"
bound = true

[[acceptance]]
text = "Agent view contains no human text"
bound = true
+++

Slice T8 of docs/design/shared/tutorial.md. Needs: T3, T4.

Env switch, human-section stripping, token budget enforced
