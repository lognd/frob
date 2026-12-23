+++
id = "01MA2PVT41V7W4YFDW6DNGVW4G"
title = "tutorial T4: frob: `first` + `tickets`"
type = "task"
category = "done"
outcome = "fixed"
priority = "medium"
points = 3
parent = "01MA2PT7PQM98J6R0K2MVTJABQ"
reporter = "lognd"
created = "2026-12-17T19:15:02Z"
updated = "2026-12-23T11:35:15Z"
idempotency_key = "e0-slice-T4"

[[acceptance]]
text = "Sh fences run"
bound = true

[[acceptance]]
text = "`ticket new --type story` appears only as a labelled refusal"
bound = true
+++

Slice T4 of docs/design/shared/tutorial.md. Needs: T1, T2.

Extend `doc_commands` to `docs/tutorial/frob/`, run in a temp repo
