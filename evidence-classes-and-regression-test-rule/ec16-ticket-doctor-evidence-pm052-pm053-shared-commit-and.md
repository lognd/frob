+++
id = "01MAMTBTDY4G28K0HCPZF83N2B"
title = "EC16: `ticket doctor --evidence`, PM052, PM053, shared-commit and cited-test lists"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAMTB76B4XGMP317ZCTG18WY"
reporter = "lognd"
created = "2026-12-24T20:02:32Z"
updated = "2026-12-24T20:02:32Z"
idempotency_key = "ec-16"

[[links]]
kind = "blocked-by"
target = "01MAMTBJY0NAWRXJKN6Y06DS7C"

[[acceptance]]
text = "The behavior in the EC16 row of docs/design/frob/evidence-classes.md section 11 is implemented and covered by tests, with the error codes and breadcrumbs the design names."
bound = false

[[acceptance]]
text = "frob check and the existing test suite stay green; the slice adds no gate to the required CI path."
bound = false
+++

`ticket doctor --evidence`, PM052, PM053, shared-commit and cited-test lists

Slice EC16 of the plan in docs/design/frob/evidence-classes.md (section 11, slice plan; section numbers there give the detail). Needs: EC5.
