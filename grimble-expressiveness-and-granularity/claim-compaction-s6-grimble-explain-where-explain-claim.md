+++
id = "01MB9EGK16101RMN3WAB9R9ZVW"
title = "Claim compaction S6: grimble explain where, explain claim, explain node fan-out"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01M5XNHDQCQBE228DR8FZ3G6WK"
reporter = "lognd"
created = "2027-01-01T20:19:28Z"
updated = "2027-01-02T03:29:47Z"
idempotency_key = "plan-S6"

[[links]]
kind = "blocked-by"
target = "01MB9EGF21AX6CD5YEYMTJNW7T"

[[acceptance]]
text = "Given an agent told to adopt frob, when it runs `grimble explain where` and `grimble explain claim NAME`, then the pages render with derived rank, members, folds and approval."
bound = false

[[acceptance]]
text = "Given any MDL line for where, when printed, then it ends with a breadcrumb to `grimble explain where`."
bound = false
+++

Discoverability: every MDL line for where ends in a see-grimble-explain-where breadcrumb.

## Start here

Read [docs/design/grimble/claim-compaction.md](docs/design/grimble/claim-compaction.md) section 9 row S6 (and 4.7). Follow its file list and acceptance; this ticket is one row of that plan.

Depends on: S2 (01MB9EGF21AX6CD5YEYMTJNW7T).
