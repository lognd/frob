+++
id = "01MA2YTAEVKB7HVCMAZ7BA7S5E"
title = '"Take the next job" without an order (SQL114)'
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-17T21:34:01Z"
updated = "2026-12-25T14:44:13Z"
labels = ["blocked-on-owner"]

[[links]]
kind = "blocked-by"
target = "01MA2YSX9H95CRRS2H5TRB622R"

[[acceptance]]
text = "`FOR UPDATE SKIP LOCKED` with LIMIT and without ORDER BY fires"
bound = false

[[acceptance]]
text = "With ORDER BY it is silent"
bound = false

[[acceptance]]
text = "The source is PostgreSQL's page on SELECT"
bound = false
+++

No word for priority comes into the language: two queues, each with its own `taken within`. What is left is the rule SQL114 of D53.

Why this text is new: D53. Decided in D01, D25 (docs/design/grimble/review-2026-12/01-decisions.md#d01, #d25). The old text stands in the history of this ticket.
