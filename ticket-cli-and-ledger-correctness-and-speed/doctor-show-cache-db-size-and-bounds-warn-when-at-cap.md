+++
id = "01MA5CGVGNNG1WDRHDFT5HJ9QA"
title = "doctor: show cache db size and bounds, warn when at cap"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MAGAR2V3A5G3QWXKEM4AGEYB"
reporter = "lognd"
created = "2026-12-18T20:12:00Z"
updated = "2026-12-31T21:25:36Z"
labels = ["standalone"]

[[acceptance]]
text = "doctor's cache section shows the database size, artifact bytes and the three bounds (text and --json); a warning names a cache at its artifact-byte or row cap."
bound = true
+++

Standalone: The shared cache now has size, row and age bounds, but doctor shows only row counts, so an operator cannot see how large the cache is or that it is at its cap.
