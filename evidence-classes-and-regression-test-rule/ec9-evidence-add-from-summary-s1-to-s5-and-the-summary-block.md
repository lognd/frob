+++
id = "01MAMTBNNEKD7BRJSB81G4J6DE"
title = "EC9: `evidence add --from-summary`: S1 to S5 and the `[summary]` block"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAMTB76B4XGMP317ZCTG18WY"
reporter = "lognd"
created = "2026-12-24T20:02:27Z"
updated = "2026-12-24T20:02:27Z"
idempotency_key = "ec-9"

[[links]]
kind = "blocked-by"
target = "01MAMTBM969N4SD4CW62M8SCPG"

[[links]]
kind = "blocked-by"
target = "01MAMTBMZ7ATAJJD0T98KCBY15"

[[acceptance]]
text = "The behavior in the EC9 row of docs/design/frob/evidence-classes.md section 11 is implemented and covered by tests, with the error codes and breadcrumbs the design names."
bound = false

[[acceptance]]
text = "frob check and the existing test suite stay green; the slice adds no gate to the required CI path."
bound = false
+++

`evidence add --from-summary`: S1 to S5 and the `[summary]` block

Slice EC9 of the plan in docs/design/frob/evidence-classes.md (section 11, slice plan; section numbers there give the detail). Needs: EC7 EC8.
