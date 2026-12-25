+++
id = "01M625YJ4JQWZS3PNKJ4SF87Q9"
title = "Test helpers are called `support`, test data `fixtures` or `mdtest`, and the exclude lists shrink"
type = "task"
category = "todo"
priority = "low"
points = 5
parent = "01M61MHM8ER57BA9VVKXDTE2G7"
reporter = "lognd"
created = "2026-10-28T21:16:39Z"
updated = "2026-12-25T14:42:33Z"
idempotency_key = "org-T2"
labels = ["no-story"]
scope = ["crates/**/tests/**"]

[[acceptance]]
text = "helpers named support, data dirs fixtures/mdtest; exclude lists in frob.toml and grimble.toml shrink after the data moves"
bound = false
+++

Move data before changing excludes. Follows T1. Org audit section 4.7 (scratchpad org-audit.md). Deferred and sequenced, not dropped.

Why this text is new: The title says what it is. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
