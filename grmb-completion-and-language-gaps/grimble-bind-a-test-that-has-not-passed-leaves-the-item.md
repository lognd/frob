+++
id = "01M7EXV0GGRFVK94Z0XS720HNE"
title = "grimble-bind: a test that has not passed leaves the item `bound`, not `verified`"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-11-15T06:20:43Z"
updated = "2026-12-25T14:47:37Z"
labels = ["no-story"]

[[acceptance]]
text = "An unrun test reports `bound`"
bound = false

[[acceptance]]
text = "The frob graph consumer agrees"
bound = false
+++

The tool says `verified` for tests never run. `verified` means passed in the newest commit with complete lists; otherwise `bound`, with why.

Why this text is new: FL28 defines `verified` and `bound`; renaming the rung to `covered` contradicts it. Decided in FL28 (docs/design/shared/open-points-2026-12/04-frob.md#fl28). The old text stands in the history of this ticket.
