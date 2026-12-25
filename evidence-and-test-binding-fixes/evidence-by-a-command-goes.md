+++
id = "01MA2NMKKYFKHZ40NVXJ18C9GB"
title = "Evidence by a command goes"
type = "bug"
category = "todo"
priority = "medium"
points = 2
parent = "01MAGAR3ZBT5YTTR9D02X288FF"
reporter = "lognd"
created = "2026-12-17T18:53:37Z"
updated = "2026-12-25T14:49:04Z"

[[links]]
kind = "blocked-by"
target = "01MAPTA22WXCVVB10TWETW1G9M"

[[acceptance]]
text = "`--provider command` answers with the table's right column"
bound = false

[[acceptance]]
text = "Old records stay readable and count as a landing"
bound = false

[[acceptance]]
text = "About 365 lines in `crates/frob-evidence/src/provider.rs` are gone"
bound = false
+++

Of 1,040 records 824 ran tests, none ever counted for more than a landing, and all 28 of December ask git whether something has landed. So the flag lists are not extended but removed, with `allowed_tools` and `report_fields`. What takes its place stands in the table of FL29. Lands after F39 (~ETW1G9M).

Why this text is new: FL29. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
