+++
id = "01M7EXV0P0YXPDKZA9KYWBF32Y"
title = "grimble-bind: evidence with TESTQ001 keeps an item at `bound`"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-11-15T06:20:44Z"
updated = "2026-12-25T14:48:43Z"
labels = ["no-story"]

[[links]]
kind = "blocked-by"
target = "01M7EXV0GGRFVK94Z0XS720HNE"

[[acceptance]]
text = "A fixture with TESTQ001 evidence reports `bound`, not `verified`"
bound = false
+++

An item whose test has no assertion cannot rise above `bound`.

Why this text is new: FL28 names the states `bound` and `verified`; there is no `covered`. Decided in FL28 (docs/design/shared/open-points-2026-12/04-frob.md#fl28). The old text stands in the history of this ticket.
