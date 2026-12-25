+++
id = "01M7EXQYHYB9SPCN8ZESJGQYW5"
title = "ticket show displays why a ticket was dropped"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAGAR2V3A5G3QWXKEM4AGEYB"
reporter = "lognd"
created = "2026-11-15T06:19:03Z"
updated = "2026-12-25T14:47:41Z"
labels = ["no-story"]

[[acceptance]]
text = "show prints the drop reason (test)"
bound = false
+++

Source: frob-audit-meta.md L1. Remedy: render the reason in ticket show . Files: crates/frob ticket verbs.

Why this text is new: There is no 'superseded' close and no `--by`: a duplicate closes with `ticket close K --duplicate-of K2` (FL29, F39 (~ETW1G9M)) and `superseded-by` is a link for old debt (FL22). Showing the drop reason is still open. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
