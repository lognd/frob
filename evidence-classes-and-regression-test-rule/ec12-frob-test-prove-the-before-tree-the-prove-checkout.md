+++
id = "01MAMTBQPNCVPV8VXC7TCQMY59"
title = "EC12: `frob test prove`: the before tree, the prove checkout, outcomes, fallback, `--repeat`; `fails-before` becomes the default"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAMTB76B4XGMP317ZCTG18WY"
reporter = "lognd"
created = "2026-12-24T20:02:29Z"
updated = "2026-12-24T20:02:29Z"
idempotency_key = "ec-12"

[[links]]
kind = "blocked-by"
target = "01MAMTBQ1PC6MBZYSX7N3R3DHS"

[[acceptance]]
text = "The behavior in the EC12 row of docs/design/frob/evidence-classes.md section 11 is implemented and covered by tests, with the error codes and breadcrumbs the design names."
bound = false

[[acceptance]]
text = "frob check and the existing test suite stay green; the slice adds no gate to the required CI path."
bound = false
+++

`frob test prove`: the before tree, the prove checkout, outcomes, fallback, `--repeat`; `fails-before` becomes the default

Slice EC12 of the plan in docs/design/frob/evidence-classes.md (section 11, slice plan; section numbers there give the detail). Needs: EC11.
