+++
id = "01M9NMHGYF58T5TQHNV1PX4EAY"
title = "crunk: an exception with an unknown rule id, or one that matches nothing, is reported"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MAG7PPV3HTM9WEDP98TTVV88"
reporter = "lognd"
created = "2026-12-12T17:24:20Z"
updated = "2026-12-25T14:41:53Z"

[[acceptance]]
text = "An unknown rule id is EXC001 with the nearest name; one that nothing needs is EXC013"
bound = false
+++

An unknown rule id is EXC001, an exception that nothing needs is EXC013, as in the other two programs.

Why this text is new: WAIVE001 goes into EXC001, the exception rule all three programs share (rules page, section 3). Decided in docs/design/shared/open-points-2026-12/01-crunk.md. The old text stands in the history of this ticket.
