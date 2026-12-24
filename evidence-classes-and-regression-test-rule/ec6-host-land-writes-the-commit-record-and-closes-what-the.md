+++
id = "01MAMTBKKAD7FFY0ZH8SVSH6NS"
title = "EC6: Host land writes the `commit` record and closes what the floors allow"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAMTB76B4XGMP317ZCTG18WY"
reporter = "lognd"
created = "2026-12-24T20:02:25Z"
updated = "2026-12-24T20:02:25Z"
idempotency_key = "ec-6"

[[links]]
kind = "blocked-by"
target = "01MAMTBJY0NAWRXJKN6Y06DS7C"

[[acceptance]]
text = "The behavior in the EC6 row of docs/design/frob/evidence-classes.md section 11 is implemented and covered by tests, with the error codes and breadcrumbs the design names."
bound = false

[[acceptance]]
text = "frob check and the existing test suite stay green; the slice adds no gate to the required CI path."
bound = false
+++

Host land writes the `commit` record and closes what the floors allow

Slice EC6 of the plan in docs/design/frob/evidence-classes.md (section 11, slice plan; section numbers there give the detail). Needs: EC5.
