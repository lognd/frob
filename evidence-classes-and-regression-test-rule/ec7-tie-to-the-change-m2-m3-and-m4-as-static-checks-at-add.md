+++
id = "01MAMTBM969N4SD4CW62M8SCPG"
title = "EC7: Tie to the change: M2, M3 and M4 as static checks at add, close and land"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAMTB76B4XGMP317ZCTG18WY"
reporter = "lognd"
created = "2026-12-24T20:02:26Z"
updated = "2026-12-24T20:02:26Z"
idempotency_key = "ec-7"

[[links]]
kind = "blocked-by"
target = "01MAMTBJY0NAWRXJKN6Y06DS7C"

[[acceptance]]
text = "The behavior in the EC7 row of docs/design/frob/evidence-classes.md section 11 is implemented and covered by tests, with the error codes and breadcrumbs the design names."
bound = false

[[acceptance]]
text = "frob check and the existing test suite stay green; the slice adds no gate to the required CI path."
bound = false
+++

Tie to the change: M2, M3 and M4 as static checks at add, close and land

Slice EC7 of the plan in docs/design/frob/evidence-classes.md (section 11, slice plan; section numbers there give the detail). Needs: EC5.
