+++
id = "01MAMTBV3EHK0M7BXC04GN181M"
title = "EC17: Scheduled audit: `frob test prove --audit`, the workflow, `E-DOCTOR-REGRESSION-UNPROVEN`"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAMTB76B4XGMP317ZCTG18WY"
reporter = "lognd"
created = "2026-12-24T20:02:32Z"
updated = "2026-12-25T02:39:58Z"
idempotency_key = "ec-17"

[[links]]
kind = "blocked-by"
target = "01MAMTBQPNCVPV8VXC7TCQMY59"

[[links]]
kind = "blocked-by"
target = "01MANH38DEHX9CY3VPRYM52KS9"

[[acceptance]]
text = "The behavior in the EC17 row of docs/design/frob/evidence-classes.md section 11 is implemented and covered by tests, with the error codes and breadcrumbs the design names."
bound = false

[[acceptance]]
text = "frob check and the existing test suite stay green; the slice adds no gate to the required CI path."
bound = false
+++

Scheduled audit: `frob test prove --audit`, the workflow, `E-DOCTOR-REGRESSION-UNPROVEN`

Slice EC17 of the plan in docs/design/frob/evidence-classes.md (section 11, slice plan; section numbers there give the detail). Needs: EC12.
