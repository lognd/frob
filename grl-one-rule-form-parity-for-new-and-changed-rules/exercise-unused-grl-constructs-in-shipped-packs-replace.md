+++
id = "01MADYTN683DVDMAKBH65VJBP7"
title = "Exercise unused GRL constructs in shipped packs; replace regex-on-code"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTG0Z0TQGK3SN8VW9HXGT"
reporter = "lognd"
created = "2026-12-22T04:05:51Z"
updated = "2026-12-25T14:42:50Z"
labels = ["standalone"]

[[acceptance]]
text = "Each has an example, and ROUTE105/107 use relations or Effect/Entry instead of code regex"
bound = false
+++

Use `let`, `knob`, `count`, `reaches` and `fix` in at least one shipped rule each.

Why this text is new: `def` and polarity no longer exist; ROUTE rules move to function, Effect and Entry. Decided in D49, D54 (docs/design/shared/open-points-2026-12/03-language.md#d49, #d54). The old text stands in the history of this ticket.
