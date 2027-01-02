+++
id = "01MB9EGF21AX6CD5YEYMTJNW7T"
title = "Claim compaction S2: lower where-claim members into synthetic claim entities, MDL009 errors"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01M5XNHDQCQBE228DR8FZ3G6WK"
reporter = "lognd"
created = "2027-01-01T20:19:24Z"
updated = "2027-01-02T03:29:47Z"
idempotency_key = "plan-S2"

[[links]]
kind = "blocked-by"
target = "01MB9C04G3TTWZ8GXEZ4892CAZ"

[[acceptance]]
text = "Given random models, when the compact claim and the hand-expanded claims are checked, then the findings are identical (the Q1 to Q5 property test)."
bound = false

[[acceptance]]
text = "Given lithos, when lowered, then there are 557 members, and the L5 edit yields exactly one CLAIM001."
bound = false

[[acceptance]]
text = "Given where-shape, where-not-number, where-vacuous or a reserved member name, when checked, then the matching MDL009 is reported."
bound = false
+++

Ship together with slice S1 (ticket 01MB9C04G3TTWZ8GXEZ4892CAZ, in progress): no parsed word without its meaning. Members read the existing flow_verdict.

## Start here

Read [docs/design/grimble/claim-compaction.md](docs/design/grimble/claim-compaction.md) section 9 row S2 (and 4.3). Follow its file list and acceptance; this ticket is one row of that plan.

Depends on: 01MB9C04G3TTWZ8GXEZ4892CAZ.
