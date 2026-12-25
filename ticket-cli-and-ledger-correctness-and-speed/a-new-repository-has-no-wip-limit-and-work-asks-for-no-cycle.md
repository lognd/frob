+++
id = "01M9P4MPF47XMK0YME34XQYEP4"
title = "A new repository has no WIP limit and `work` asks for no cycle"
type = "bug"
category = "todo"
priority = "medium"
points = 2
parent = "01MAGAR2V3A5G3QWXKEM4AGEYB"
reporter = "lognd"
created = "2026-12-12T22:05:41Z"
updated = "2026-12-25T14:42:38Z"

[[acceptance]]
text = "Two parallel agents can take tickets in a freshly initialised repository without a WIP or not-in-cycle refusal"
bound = false
+++

In a repository made by `frob init` neither a limit on work in progress nor a cycle stands between an agent and a ticket (FL27).

Why this text is new: The work limit is off in a new repository and `sprint_gate` goes. Decided in FL16, FL27 (docs/design/shared/open-points-2026-12/04-frob.md#fl16, #fl27). The old text stands in the history of this ticket.
