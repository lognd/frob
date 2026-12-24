+++
id = "01MAMTBJY0NAWRXJKN6Y06DS7C"
title = "EC5: Floors: `[pm.evidence] landed_max_points`, the floor table, monotone type and points, M5, `E-DONE-CLASS-LOW`, the reworded `E-EVIDENCE-MISSING`"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAMTB76B4XGMP317ZCTG18WY"
reporter = "lognd"
created = "2026-12-24T20:02:24Z"
updated = "2026-12-24T20:02:24Z"
idempotency_key = "ec-5"

[[links]]
kind = "blocked-by"
target = "01MAMTBHDXRDBZDGGVS182S5BY"

[[links]]
kind = "blocked-by"
target = "01MAMTBJ8H9FENRB8E0AP6H2TT"

[[acceptance]]
text = "The behavior in the EC5 row of docs/design/frob/evidence-classes.md section 11 is implemented and covered by tests, with the error codes and breadcrumbs the design names."
bound = false

[[acceptance]]
text = "frob check and the existing test suite stay green; the slice adds no gate to the required CI path."
bound = false
+++

Floors: `[pm.evidence] landed_max_points`, the floor table, monotone type and points, M5, `E-DONE-CLASS-LOW`, the reworded `E-EVIDENCE-MISSING`

Slice EC5 of the plan in docs/design/frob/evidence-classes.md (section 11, slice plan; section numbers there give the detail). Needs: EC3 EC4.
