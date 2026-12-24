+++
id = "01MAMTBGK3DYJY0179CC5P70VP"
title = "EC2: Provider `commit`: `evidence add --provider commit`, checks L1 and L2, the `[commit]` block, default commits from the `land` event and `named::scan`"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAMTB76B4XGMP317ZCTG18WY"
reporter = "lognd"
created = "2026-12-24T20:02:22Z"
updated = "2026-12-24T20:02:22Z"
idempotency_key = "ec-2"

[[links]]
kind = "blocked-by"
target = "01MAMTBFS5A87D0J5YXF6ZD24X"

[[acceptance]]
text = "The behavior in the EC2 row of docs/design/frob/evidence-classes.md section 11 is implemented and covered by tests, with the error codes and breadcrumbs the design names."
bound = false

[[acceptance]]
text = "frob check and the existing test suite stay green; the slice adds no gate to the required CI path."
bound = false
+++

Provider `commit`: `evidence add --provider commit`, checks L1 and L2, the `[commit]` block, default commits from the `land` event and `named::scan`

Slice EC2 of the plan in docs/design/frob/evidence-classes.md (section 11, slice plan; section numbers there give the detail). Needs: EC1.
