+++
id = "01MA62ZNDWAHQ6YM9R7T59TP30"
title = "frob land for builder branches: safe conflict handling instead of manual cherry-pick"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAGAR1Q8HHMK4RHBMC5F8954"
reporter = "lognd"
created = "2026-12-19T02:44:34Z"
updated = "2026-12-23T03:16:06Z"
labels = ["standalone"]

[[acceptance]]
text = "frob can land a local builder branch onto dev-next with conflict detection that stops and names each conflicted file instead of leaving a hand merge, runs the configured checks, and never loses either side of a both-added hunk"
bound = false
+++

Standalone: Owner request 2026-12-19: be careful about cherry-picking builder branches; build frob functionality to land them safely
