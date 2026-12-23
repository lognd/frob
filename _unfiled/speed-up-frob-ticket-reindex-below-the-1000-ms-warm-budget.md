+++
id = "01MAGHJP0293X049D36TJ8ACCK"
title = "Speed up frob ticket reindex below the 1000 ms warm budget"
type = "task"
category = "todo"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-23T04:12:01Z"
updated = "2026-12-23T04:12:01Z"
labels = ["standalone"]

[[acceptance]]
text = "frob ticket reindex --check warm median stays under 1000 ms on the real ledger"
bound = false
+++

Standalone: performance fix tracked by the profile budget, no epic
