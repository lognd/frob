+++
id = "01MANH3734EKTG5NWKWG6771V5"
title = "Slow lane: command timing, fuzz, cone comparison, binaries, macOS"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAGAR54YDQTVZHSXT30KA66Z"
reporter = "lognd"
created = "2026-12-25T02:39:47Z"
updated = "2026-12-25T14:46:04Z"
idempotency_key = "throughput-2026-12-FN08"
labels = ["no-story"]
scope = [".github/workflows/**", "crates/frob-release/**"]

[[links]]
kind = "blocked-by"
target = "01MANH36FEW42SNTQT7R82EFWD"

[[acceptance]]
text = "No new tested commit: nothing runs"
bound = false

[[acceptance]]
text = "At most 6 jobs at the same time"
bound = false

[[acceptance]]
text = "Red opens one ticket with an owner and a due date 72 hours later. The same check red again adds a comment, not a second ticket"
bound = false

[[acceptance]]
text = "A release is refused while such a ticket is open, and the message names it. Past it leads only `frob release cut VERSION --override K --reason TEXT` with a yes for `release:VERSION:K`"
bound = false

[[acceptance]]
text = "No machine from GitHub for macOS is reported and is never red"
bound = false
+++

A workflow of its own, every 3 hours on the newest tested commit, and by hand before a release. Takes over 8H64S4D. The check that every command has a timing scenario stays before landing: it is one of the structural tests. Decision text with a snippet: docs/design/shared/throughput-2026-12/01-design.md (FL13).

Plan: docs/design/shared/throughput-2026-12/01-design.md (FL13) and 02-tickets.md, key FN08.

Why this text is new: FL14: one way past an open repair. Decided in FL14 (docs/design/shared/open-points-2026-12/04-frob.md#fl14). The old text stands in the history of this ticket.
