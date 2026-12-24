+++
id = "01MAMTBHDXRDBZDGGVS182S5BY"
title = "EC3: Provider `commit`: scope and substantive lines (L3), survival and revert detection (L4), re-run at close and land"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAMTB76B4XGMP317ZCTG18WY"
reporter = "lognd"
created = "2026-12-24T20:02:23Z"
updated = "2026-12-24T20:02:23Z"
idempotency_key = "ec-3"

[[links]]
kind = "blocked-by"
target = "01MAMTBGK3DYJY0179CC5P70VP"

[[acceptance]]
text = "The behavior in the EC3 row of docs/design/frob/evidence-classes.md section 11 is implemented and covered by tests, with the error codes and breadcrumbs the design names."
bound = false

[[acceptance]]
text = "frob check and the existing test suite stay green; the slice adds no gate to the required CI path."
bound = false
+++

Provider `commit`: scope and substantive lines (L3), survival and revert detection (L4), re-run at close and land

Slice EC3 of the plan in docs/design/frob/evidence-classes.md (section 11, slice plan; section numbers there give the detail). Needs: EC2.
