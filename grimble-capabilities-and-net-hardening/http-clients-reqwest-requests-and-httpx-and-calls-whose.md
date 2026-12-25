+++
id = "01M68WXG6BGAJ356HFJGFXAT96"
title = "HTTP clients reqwest, requests and httpx, and calls whose address nobody can know"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-10-31T11:53:28Z"
updated = "2026-12-25T14:46:09Z"
labels = ["no-story"]
scope = ["crates/gob-frameworks/**"]

[[acceptance]]
text = "reqwest, requests and httpx are clients; a call whose address is unknown is one place of cause `unresolved-edge`, not an edge to every route"
bound = false
+++

Found while working ~0ETTMMF. Opaque calls produce no edge today.

Why this text is new: Rows for servers belong to L07 (~YBCD8HT) and B-tickets of Express and Django; clients are left. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
