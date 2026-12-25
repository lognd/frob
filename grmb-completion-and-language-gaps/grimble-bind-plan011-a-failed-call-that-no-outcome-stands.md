+++
id = "01M6NZN0940MRRHBGBP4TP3HYX"
title = "grimble-bind: PLAN011, a failed call that no outcome stands for"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-11-05T13:51:23Z"
updated = "2026-12-25T14:42:35Z"
labels = ["no-story"]
scope = ["crates/grimble-bind/**"]

[[acceptance]]
text = "A fixture with an unmapped failure reports PLAN011, a mapped one does not"
bound = false
+++

Uses the `SOURCE => OUTCOME` lines of the step and bound code facts.

Why this text is new: PLAN011 now means a call failure that no outcome stands for. Decided in D34 (docs/design/grimble/review-2026-12/01-decisions.md#d34). The old text stands in the history of this ticket.
