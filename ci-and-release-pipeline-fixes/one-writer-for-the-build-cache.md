+++
id = "01MANH37QJE816Z8E2TZDY0WXJ"
title = "One writer for the build cache"
type = "chore"
category = "todo"
priority = "medium"
points = 1
parent = "01MAGAR54YDQTVZHSXT30KA66Z"
reporter = "lognd"
created = "2026-12-25T02:39:48Z"
updated = "2026-12-25T02:39:48Z"
idempotency_key = "throughput-2026-12-FN09"
labels = ["no-story"]
scope = [".github/workflows/**"]

[[links]]
kind = "blocked-by"
target = "01MANH36FEW42SNTQT7R82EFWD"

[[acceptance]]
text = "Only the full run on `dev-next` writes"
bound = false

[[acceptance]]
text = "After one week a comment says how full the store is and how many of the quick checks' requests hit (aim: 80%)"
bound = false
+++

The store is over its 10 GB, and entries that were not used for about 1.5 hours are thrown out. Quick checks and slow lane only read it. Fuzz, command timing and cone comparison no longer save their folders (2.2 GB). Decision text with a snippet: docs/design/shared/throughput-2026-12/01-design.md (FL11).

Plan: docs/design/shared/throughput-2026-12/01-design.md (FL11) and 02-tickets.md, key FN09.
