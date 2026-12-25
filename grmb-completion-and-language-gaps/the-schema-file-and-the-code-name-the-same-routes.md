+++
id = "01M7EXXP93BZCBBRXDNCM1RZAG"
title = "The schema file and the code name the same routes"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-11-15T06:22:11Z"
updated = "2026-12-25T14:45:19Z"
labels = ["no-story"]

[[links]]
kind = "blocked-by"
target = "01M7EXXP5JKPMV1M017ST0KS1S"

[[acceptance]]
text = "A route in the file that no code serves is an Error at the route"
bound = false

[[acceptance]]
text = "A way in that the file does not name is an Error at the code"
bound = false

[[acceptance]]
text = "Where the ways in cannot be read it is one `no-route-table`"
bound = false

[[acceptance]]
text = "For a file that the program itself writes nothing is reported twice (GEN001). The number of the rule comes from `cargo dev new-rule ROUTE`"
bound = false
+++

An OpenAPI file that a `shape` names and the ways in of the same node must agree.

Why this text is new: Waypoints are gone. A way in is an `Entry` (D52), and a schema file is a `shape` (D41), so both sides can be compared. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
