+++
id = "01MB9EGFYFKQFQ49DP2RZ5JZP1"
title = "Claim compaction S3: bind members through dep_claims and noflow, findings carry parent and root"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MBA7A9P1Q02Z4HSJ6VBSPS86"
reporter = "lognd"
created = "2027-01-01T20:19:25Z"
updated = "2027-01-02T03:33:01Z"
idempotency_key = "plan-S3"

[[links]]
kind = "blocked-by"
target = "01MB9EGF21AX6CD5YEYMTJNW7T"

[[acceptance]]
text = "Given a possible edge, when bound, then exactly the members whose read part holds it are Unresolved (Q3, Q4)."
bound = false

[[acceptance]]
text = "Given a `flows to` member item and a joining flow, when bound, then the item is Withdrawn."
bound = false
+++

Members flow through the existing bind paths unchanged.

## Start here

Read [docs/design/grimble/claim-compaction.md](docs/design/grimble/claim-compaction.md) section 9 row S3. Follow its file list and acceptance; this ticket is one row of that plan.

Depends on: S2 (01MB9EGF21AX6CD5YEYMTJNW7T).
