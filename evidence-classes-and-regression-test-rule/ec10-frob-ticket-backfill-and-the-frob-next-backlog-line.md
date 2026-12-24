+++
id = "01MAMTBPBH9BR9BS8E8VJ24QYR"
title = "EC10: `frob ticket backfill` and the `frob next` backlog line"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAMTB76B4XGMP317ZCTG18WY"
reporter = "lognd"
created = "2026-12-24T20:02:28Z"
updated = "2026-12-24T20:02:28Z"
idempotency_key = "ec-10"

[[links]]
kind = "blocked-by"
target = "01MAMTBKKAD7FFY0ZH8SVSH6NS"

[[links]]
kind = "blocked-by"
target = "01MAMTBNNEKD7BRJSB81G4J6DE"

[[acceptance]]
text = "The behavior in the EC10 row of docs/design/frob/evidence-classes.md section 11 is implemented and covered by tests, with the error codes and breadcrumbs the design names."
bound = false

[[acceptance]]
text = "frob check and the existing test suite stay green; the slice adds no gate to the required CI path."
bound = false
+++

`frob ticket backfill` and the `frob next` backlog line

Slice EC10 of the plan in docs/design/frob/evidence-classes.md (section 11, slice plan; section numbers there give the detail). Needs: EC6 EC9.
