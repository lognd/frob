+++
id = "01MB9EGGX04CK3PZ5KPZHHJ14G"
title = "Claim compaction S4: fold refused and Unresolved members in text output"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MBA7A9P1Q02Z4HSJ6VBSPS86"
reporter = "lognd"
created = "2027-01-01T20:19:26Z"
updated = "2027-01-02T03:33:01Z"
idempotency_key = "plan-S4"

[[links]]
kind = "blocked-by"
target = "01MB9EGFYFKQFQ49DP2RZ5JZP1"

[[acceptance]]
text = "Given lithos's worst edge (34 members), when checked in text mode, then one grouped block is printed."
bound = false

[[acceptance]]
text = "Given `--json`, when checked, then all 34 members are listed and only parent and root fields are added."
bound = false
+++

Must land before lithos migrates (D2's condition).

## Start here

Read [docs/design/grimble/claim-compaction.md](docs/design/grimble/claim-compaction.md) section 9 row S4 (and 4.5). Follow its file list and acceptance; this ticket is one row of that plan.

Depends on: S3 (01MB9EGFYFKQFQ49DP2RZ5JZP1).
