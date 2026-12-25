+++
id = "01M7EXR3YJWH907R3CGKY6FVVZ"
title = "ticket list --doable --disjoint N"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAGAR2V3A5G3QWXKEM4AGEYB"
reporter = "lognd"
created = "2026-11-15T06:19:09Z"
updated = "2026-12-25T14:46:42Z"
labels = ["no-story"]

[[acceptance]]
text = "It lists up to N tickets that can start and name no common file"
bound = false
+++

A coordinator who starts three agents wants three tickets that touch no common file. Files are never held (FL16), so this is only a list.

Why this text is new: `ticket doable` is `ticket list --doable`, and files are never leased. Decided in FL16, FL23 (docs/design/shared/open-points-2026-12/04-frob.md#fl16, #fl23). The old text stands in the history of this ticket.
