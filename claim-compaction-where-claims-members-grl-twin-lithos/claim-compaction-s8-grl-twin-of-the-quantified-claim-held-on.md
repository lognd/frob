+++
id = "01MB9EGMQC22NJGYBDDV43T8E7"
title = "Claim compaction S8: GRL twin of the quantified claim (held on model.flows side relation)"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MBA7A9P1Q02Z4HSJ6VBSPS86"
reporter = "lognd"
created = "2027-01-01T20:19:30Z"
updated = "2027-01-02T03:33:01Z"
idempotency_key = "plan-S8"

[[links]]
kind = "blocked-by"
target = "01MADYTK8PXCMRECGB0WGDSH79"

[[links]]
kind = "blocked-by"
target = "01MB9EGF21AX6CD5YEYMTJNW7T"

[[acceptance]]
text = "Given the S2 random models, when the GRL rule runs, then its rows equal the refuted members (parity test)."
bound = false
+++

Held until the side-relation ticket 01MADYTK8PXCMRECGB0WGDSH79 lands (parity rule: every std check also in GRL).

## Start here

Read [docs/design/grimble/claim-compaction.md](docs/design/grimble/claim-compaction.md) section 9 row S8 and 4.8. Follow its file list and acceptance; this ticket is one row of that plan.

Depends on: S2 (01MB9EGF21AX6CD5YEYMTJNW7T), 01MADYTK8PXCMRECGB0WGDSH79.
