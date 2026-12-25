+++
id = "01M9Q0TZZ37KKAN3GA8G46XB70"
title = "Every rule id that a program can print has a page"
type = "bug"
category = "todo"
priority = "medium"
points = 2
parent = "01MA2PT9FREMZ9KWERVWS4T09B"
reporter = "lognd"
created = "2026-12-13T06:18:28Z"
updated = "2026-12-25T14:46:03Z"

[[acceptance]]
text = "A test takes every rule id that a program can print, from the code and not from a list by hand, and compares it with `docs/reference/rules`"
bound = false

[[acceptance]]
text = "`explain` prints the page of `GATE001`, `MDT001` and `MDT002`"
bound = false
+++

`frob explain GATE001`, `MDT001` and `MDT002` answer "no rule", although the programs print these ids. `TW006` is no rule any more (C31 (~KDXNHWV)).

Why this text is new: TW006 goes with C31 (~KDXNHWV); the rest of the finding stands. Decided in CK5,FL21 (docs/design/shared/open-points-2026-12/01-crunk.md#ck5; docs/design/shared/open-points-2026-12/04-frob.md#fl21). The old text stands in the history of this ticket.
