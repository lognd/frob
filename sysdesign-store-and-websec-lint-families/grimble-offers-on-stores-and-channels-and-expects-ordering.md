+++
id = "01M9X0E2WM4V5SXFT6EGSRS9N2"
title = "grimble: `offers` on stores and channels, and `expects ordering per KEY`"
type = "task"
category = "todo"
priority = "medium"
points = 8
parent = "01MA2PTCHWCT8EHXTRFS62YRSH"
reporter = "lognd"
created = "2026-12-15T14:06:51Z"
updated = "2026-12-25T14:46:15Z"

[[acceptance]]
text = "An unmet expectation is an Error and each new form has firing and clean examples"
bound = false
+++

Add `offers` on stores and channels, `expects ordering per KEY` on the relying step, and the file comparison (R21).

Why this text is new: `dimension` and `always` are cut and `needs` is gone, as the ticket's note says. Decided in D02, D24, D28 (docs/design/grimble/review-2026-12/01-decisions.md#d02, #d24, #d28). The old text stands in the history of this ticket.
