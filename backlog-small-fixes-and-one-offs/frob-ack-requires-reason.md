+++
id = "01M7EX854F06ABNHZ0BRHMFJ00"
title = "frob ack requires --reason"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAGAR8JEG92DY51CMKSAEPVH"
reporter = "lognd"
created = "2026-11-15T06:10:26Z"
updated = "2026-12-25T14:47:29Z"
labels = ["no-story"]

[[acceptance]]
text = "`ack` without a reason is refused"
bound = false

[[acceptance]]
text = "The reason stands in the line in `frob.acks` and in `frob explain`"
bound = false
+++

`ack` says that somebody looked again and why the text still holds (FL21). Without a reason the line is worth nothing to the next reader.

Why this text is new: FL21. Decided in FL21, FL23 (docs/design/shared/open-points-2026-12/04-frob.md#fl21, #fl23). The old text stands in the history of this ticket.
