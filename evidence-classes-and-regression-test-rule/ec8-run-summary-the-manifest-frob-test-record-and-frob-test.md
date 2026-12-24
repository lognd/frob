+++
id = "01MAMTBMZ7ATAJJD0T98KCBY15"
title = "EC8: Run summary: the manifest, `frob test record` and `frob test show`; `frob test run` writes one"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAMTB76B4XGMP317ZCTG18WY"
reporter = "lognd"
created = "2026-12-24T20:02:26Z"
updated = "2026-12-24T20:02:26Z"
idempotency_key = "ec-8"

[[acceptance]]
text = "The behavior in the EC8 row of docs/design/frob/evidence-classes.md section 11 is implemented and covered by tests, with the error codes and breadcrumbs the design names."
bound = false

[[acceptance]]
text = "frob check and the existing test suite stay green; the slice adds no gate to the required CI path."
bound = false
+++

Run summary: the manifest, `frob test record` and `frob test show`; `frob test run` writes one

Slice EC8 of the plan in docs/design/frob/evidence-classes.md (section 11, slice plan; section numbers there give the detail).
