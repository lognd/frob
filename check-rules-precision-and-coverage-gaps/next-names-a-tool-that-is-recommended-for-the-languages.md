+++
id = "01M7EXT64M1YDK6Y9DN9MCPYZK"
title = "`next` names a tool that is recommended for the languages found and not bound"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAGAR7A1NF1GRHTX78MNW08H"
reporter = "lognd"
created = "2026-11-15T06:20:16Z"
updated = "2026-12-25T14:48:56Z"
idempotency_key = "static-research-k6"
labels = ["no-story"]

[[links]]
kind = "blocked-by"
target = "01M7EXT3X9DSSHYJWNQ4ZQPV00"

[[links]]
kind = "blocked-by"
target = "01MAPT9FBZMJEFT3B9TG9GAAN5"

[[acceptance]]
text = "A Python repository without ruff gets one line in `next` with the line to add; with it, none"
bound = false

[[acceptance]]
text = "At most one tool per language and job is recommended"
bound = false
+++

Each description of a tool says for which languages it is recommended (`[meta] recommended`). `next` prints one line per missing tool, with the line to add. No rule TOOL003. Needs F07 (~G9GAAN5).

Why this text is new: FL25: a missing tool is a line in `next`, never a finding. Decided in FL25 (docs/design/shared/open-points-2026-12/04-frob.md#fl25). The old text stands in the history of this ticket.
