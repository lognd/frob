+++
id = "01M1T07NZHY0GE2719TCJ3RQQ5"
title = "SEC105: an error text from outside reaches the screen"
type = "security"
category = "todo"
priority = "low"
points = 5
parent = "01M1T07NZ7QPBX3WD3ZVWSJX8H"
reporter = "agent"
created = "2026-09-06T00:00:00Z"
updated = "2026-12-25T14:48:59Z"
aliases = ["T-4081"]
labels = ["v1-cluster:B4", "triage:accepted"]
scope = ["src/frob/gates/_secrets.py"]

[[links]]
kind = "blocked-by"
target = "01MAPTAN53F95PXW56VCGZAPZP"

[[acceptance]]
text = "`setError(err.message)` in a `catch` is SEC105; a text that a function of the project maps first is clean"
bound = false

[[acceptance]]
text = "`this.setState({ error: err.message })` is found as well; another setter is not looked at"
bound = false
+++

Only for setters of `useState` and `this.setState` whose value comes from `catch` or from a response. Needs L09 (~CGZAPZP).

Why this text is new: Small point 2 of page 04. Decided in small point 2 of docs/design/shared/open-points-2026-12/04-frob.md#small. The old text stands in the history of this ticket.
