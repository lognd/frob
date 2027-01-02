+++
id = "01MB9EGJ5QRTKTMDTMV0WG9WKN"
title = "Claim compaction S5: accept on C[X, Y] member references and member-removal approval"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MBA7A9P1Q02Z4HSJ6VBSPS86"
reporter = "lognd"
created = "2027-01-01T20:19:27Z"
updated = "2027-01-02T03:33:01Z"
idempotency_key = "plan-S5"

[[links]]
kind = "blocked-by"
target = "01MB9EGFYFKQFQ49DP2RZ5JZP1"

[[acceptance]]
text = "Given an attr edit that removes members, when checked, then it is inert until approved."
bound = false

[[acceptance]]
text = "Given added members, when checked, then nothing is needed."
bound = false

[[acceptance]]
text = "Given an accept on the parent claim, when checked, then it is refused with accept-names-member."
bound = false
+++

Extend claim_approval.rs from survives to member removal; fingerprint is the sorted member set.

## Start here

Read [docs/design/grimble/claim-compaction.md](docs/design/grimble/claim-compaction.md) section 9 row S5 (and 4.4). Follow its file list and acceptance; this ticket is one row of that plan.

Depends on: S3 (01MB9EGFYFKQFQ49DP2RZ5JZP1).
