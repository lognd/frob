+++
id = "01MAMF8M29C4YJZQ61KTMJKXNE"
title = "refactor rename: carry lock rows whose only changed facet is sig (rename), recomputing sig"
type = "task"
category = "todo"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-24T16:48:33Z"
updated = "2026-12-24T20:21:54Z"
labels = ["standalone"]

[[acceptance]]
text = "rename --source-done carries a self-ack lock row when body, doc, attr, contract equal and writes the recomputed sig with a Rename log entry; reviewed rows stay reapprove; tests"
bound = false
+++

Standalone: follow-up of 01MAKF7T90GM2NM0EHC2NCBBZ7: rename lock rows still reapprove
