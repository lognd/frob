+++
id = "01MA545JD6NAMJENFNB0Y3M9M5"
title = "gob-cache: bound small tables and vacuum after eviction"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-18T17:46:02Z"
updated = "2026-12-19T00:31:47Z"
labels = ["standalone"]

[[acceptance]]
text = "small tables bounded, file shrinks after eviction"
bound = true
+++

Standalone: cache growth follow-up to 97910aabfe
