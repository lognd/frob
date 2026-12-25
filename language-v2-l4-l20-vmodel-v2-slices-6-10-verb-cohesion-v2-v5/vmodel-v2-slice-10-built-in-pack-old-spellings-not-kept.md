+++
id = "01MA2Z3GF4P6J3SYJ7R36H5XDH"
title = "vmodel v2 slice 10: built-in pack, old spellings not kept"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PT6WWD7NS2KGW2ARP70E1"
reporter = "lognd"
created = "2026-12-17T21:39:02Z"
updated = "2026-12-25T14:42:10Z"

[[acceptance]]
text = "The built-in pack loads and every old spelling is refused with its new line"
bound = false
+++

Ship the built-in pack. Old v1 spellings are not accepted: the commit that changes a form converts the files and the message names the new form.

Why this text is new: D24/D45 cut old forms before version 1; no old name keeps running. Decided in D24, D45, FL23 (docs/design/grimble/review-2026-12/01-decisions.md#d24, #d45; docs/design/shared/open-points-2026-12/04-frob.md#fl23). The old text stands in the history of this ticket.
