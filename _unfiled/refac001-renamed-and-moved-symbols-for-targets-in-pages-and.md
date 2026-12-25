+++
id = "01MAJWJJ1W2CDSP4N31QQE737S"
title = "REFAC001: renamed and moved symbols, for targets in pages and `frob:` lines"
type = "task"
category = "todo"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-24T02:02:41Z"
updated = "2026-12-25T14:47:19Z"
labels = ["standalone"]

[[acceptance]]
text = "REFAC001 also fires when a target in a doc link or a `frob:` line is gone and a symbol with the same digest stands elsewhere, and prints the exact `frob refactor rename` or `move`; fixtures for a rename, a move and a change that is more than a move, which prints nothing"
bound = false
+++

Standalone: refactoring.md slice gap found by the refactor capability audit 2026-12-23

Why this text is new: The lock file goes (FL21); links are compared with the base. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
