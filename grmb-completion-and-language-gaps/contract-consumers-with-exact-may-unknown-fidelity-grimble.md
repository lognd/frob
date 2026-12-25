+++
id = "01M7EXXPKR06QYTD7NJ5SDC9K4"
title = "Contract consumers with Exact/May/Unknown fidelity (`grimble contract show NAME`)"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-11-15T06:22:12Z"
updated = "2026-12-25T14:42:45Z"
labels = ["no-story"]

[[links]]
kind = "blocked-by"
target = "01M7EXXP1YXB5DY9WKF73E4B3S"

[[acceptance]]
text = "The output lists each consumer with members and fidelity"
bound = false

[[acceptance]]
text = "Unknown readers are shown, never dropped"
bound = false
+++

Who reads a field of a contract, and how sure is that: certainly, perhaps, or cannot tell. The command ends in `show` like every command that only reads (FL23).

Why this text is new: A reading command must end in show, list, status, explain, diff or next. Decided in FL23 (docs/design/shared/open-points-2026-12/04-frob.md#fl23). The old text stands in the history of this ticket.
