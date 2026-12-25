+++
id = "01M9NNE7Q8GP4DPE2T52PPRCDJ"
title = "`frob work` refuses while `frob.toml` is not committed, and prints the line to commit it"
type = "bug"
category = "todo"
priority = "medium"
points = 1
parent = "01MAGAR1Q8HHMK4RHBMC5F8954"
reporter = "lognd"
created = "2026-12-12T17:39:59Z"
updated = "2026-12-25T14:42:04Z"

[[acceptance]]
text = "With an uncommitted `frob.toml` nothing is created, and the message prints the line that commits it"
bound = false
+++

A worktree without the settings file fails later at a place that says nothing about the cause.

Why this text is new: Decided on 25 December 2026. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
