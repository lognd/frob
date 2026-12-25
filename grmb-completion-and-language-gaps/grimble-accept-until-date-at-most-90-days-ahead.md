+++
id = "01M6RHZH5MGY64P565P63A06MC"
title = "grimble: `accept until=DATE`, at most 90 days ahead"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-11-06T13:50:11Z"
updated = "2026-12-25T14:42:49Z"
idempotency_key = "grimble-accept-until"

[[acceptance]]
text = "A date more than 90 days ahead is refused, a past date is an Error, and accept with neither until= nor ticket= is refused"
bound = false
+++

An exception that ends has a day or a ticket (D44, FL22). The day is at most 90 days away, so that somebody looks again.

Why this text is new: The date has a limit and `accept` needs one end. Decided in D44 (docs/design/grimble/review-2026-12/01-decisions.md#d44). The old text stands in the history of this ticket.
