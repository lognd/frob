+++
id = "01MAN76NVAGEGWPVNDPKB68QEB"
title = "Repair the GRL design pages that contradict each other"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MAFWTG0Z0TQGK3SN8VW9HXGT"
reporter = "lognd"
created = "2026-12-24T23:46:55Z"
updated = "2027-01-01T12:46:08Z"
idempotency_key = "review-2026-12-N03"
labels = ["no-story"]
scope = ["docs/design/shared/**"]

[[acceptance]]
text = "Every row marked N03 that names no decision is done, and each one that was left is named in a comment on R26"
bound = true

[[acceptance]]
text = "The year, the doi and the date in the three literature rows are the ones in the table"
bound = true
+++

The rows marked N03 in 07-repairs.md. Add one sentence to the surface-syntax page: a rule says what to report (`forbid`, `require`), a model says what must be true (`never`). Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D16). No story: a slice of the language design.
