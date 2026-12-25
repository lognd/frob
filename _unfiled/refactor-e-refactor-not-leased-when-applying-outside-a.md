+++
id = "01MAKA8ZH3PHQ28AT7H05E6Z64"
title = "refactor: E-REFACTOR-NOT-LEASED when applying outside a leased scope"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-24T06:02:07Z"
updated = "2026-12-25T10:05:15Z"
labels = ["standalone"]

[[acceptance]]
text = "refactor apply on a path outside the leased scope fails with E-REFACTOR-NOT-LEASED naming frob work, with a test and an error-catalog entry"
bound = true
+++

Follow-up to the frob refactor rename first slice on dev-next (df3ee396d60); see docs/design/shared/refactoring.md.

Standalone: refactor rename first slice follow-up (refactoring.md status, commit df3ee396d60); no refactoring epic exists
