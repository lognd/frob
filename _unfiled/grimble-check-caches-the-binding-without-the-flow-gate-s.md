+++
id = "01MAP8ZKC0SYBHRRCYCEK7SKWA"
title = "grimble check caches the binding without the flow gate's base ref, so check-then-commit never fires FLOW014"
type = "task"
category = "todo"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-25T09:37:14Z"
updated = "2026-12-25T10:30:50Z"
labels = ["standalone"]

[[acceptance]]
text = "grimble check after a first commit fires FLOW014 whether or not a check ran before it; a CLI test locks it"
bound = false
+++

Standalone: found by a reviewer; no fitting epic
