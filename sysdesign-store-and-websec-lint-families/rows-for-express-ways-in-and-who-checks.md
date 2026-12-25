+++
id = "01M35RZY8TCGS4TV75ZBRG0VTQ"
title = "Rows for Express: ways in and who checks"
type = "task"
category = "todo"
priority = "low"
points = 3
parent = "01MA2PTCHWCT8EHXTRFS62YRSH"
reporter = "human"
created = "2026-09-23T00:00:00Z"
updated = "2026-12-25T14:48:58Z"
aliases = ["T-5402"]
labels = ["v1-cluster:B2", "area:grimble", "triage:accepted", "milestone:0.538.0"]

[[links]]
kind = "blocked-by"
target = "01MAPTA3Z251ASGVCMYYBCD8HT"

[[links]]
kind = "blocked-by"
target = "01MAPTAPEFK9P90GK5P7NY6AGA"

[[acceptance]]
text = "`app.get`, `router.post` and a mounted router are ways in with their full path"
bound = false

[[acceptance]]
text = "`app.use(requireUser)` in front of a route counts as its check when the function can refuse"
bound = false
+++

Routes, routers and middleware of Express fill `Entry` (D52); what a middleware checks fills `verify` (D55). Needs L07 (~YBCD8HT) and L11 (~7NY6AGA).

Why this text is new: D52: a framework is rows, not a kind of its own. Decided in D52 (docs/design/shared/open-points-2026-12/03-language.md#d52). The old text stands in the history of this ticket.
