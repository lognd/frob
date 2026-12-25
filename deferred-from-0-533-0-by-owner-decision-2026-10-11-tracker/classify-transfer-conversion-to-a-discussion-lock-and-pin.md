+++
id = "01M4052V3C65G7JS98ATDGNRJB"
title = "Classify transfer, conversion to a discussion, lock and pin: report, never act"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M3ZX77302X3HQF4Z4P7WC0WS"
reporter = "lognd"
created = "2026-10-03T05:51:38Z"
updated = "2026-12-25T14:47:50Z"
idempotency_key = "m2-mirror2-classify"
labels = ["milestone:2", "area:mirror", "no-story"]
scope = ["crates/frob-mirror/src/classify.rs"]

[[acceptance]]
text = "Given a transferred issue or one converted to a discussion, then it stands in the output of `mirror run` and nothing is written"
bound = false

[[acceptance]]
text = "Given a locked or pinned issue, when reconciled, then the state is reported and no unlock or unpin is attempted"
bound = false
+++

Implements mirror.md section 3.6 (last bullet).

A transferred issue, one converted to a discussion, and a locked or pinned issue are classified and reported in mirror status, never acted on blindly.

no-story: internal engineering task in frob-mirror; it has no direct user-visible outcome of its own, which is carried by its parent/epic or by the release notes.

Why this text is new: There is no `mirror status` any more (FL18). Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
