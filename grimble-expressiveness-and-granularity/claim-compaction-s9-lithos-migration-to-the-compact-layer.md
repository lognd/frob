+++
id = "01MB9EGNNYRM4VM9WSDJ8PNNBH"
title = "Claim compaction S9: lithos migration to the compact layer claim"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01M5XNHDQCQBE228DR8FZ3G6WK"
reporter = "lognd"
created = "2027-01-01T20:19:31Z"
updated = "2027-01-02T03:29:47Z"
idempotency_key = "plan-S9"

[[links]]
kind = "blocked-by"
target = "01MB9EGGX04CK3PZ5KPZHHJ14G"

[[acceptance]]
text = "Given the lithos model, when migrated, then section 8 step 5 holds: the 143 generated noflow claims are replaced by one claim with identical findings."
bound = false
+++

Work in the lithos repository: tools/arch_to_grmb.py and design/model.grmb. Needs S4 first.

## Start here

Read [docs/design/grimble/claim-compaction.md](docs/design/grimble/claim-compaction.md) section 8 and 9 row S9. Follow its file list and acceptance; this ticket is one row of that plan.

Depends on: S4 (01MB9EGGX04CK3PZ5KPZHHJ14G).
