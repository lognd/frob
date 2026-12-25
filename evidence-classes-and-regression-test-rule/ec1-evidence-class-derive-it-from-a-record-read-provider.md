+++
id = "01MAMTBFS5A87D0J5YXF6ZD24X"
title = "EC1: Evidence class: derive it from a record, read provider `commit`, print it per criterion in `ticket show`, the brief and `evidence list`"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MAMTB76B4XGMP317ZCTG18WY"
reporter = "lognd"
created = "2026-12-24T20:02:21Z"
updated = "2026-12-25T10:05:15Z"
idempotency_key = "ec-1"

[[acceptance]]
text = "The behavior in the EC1 row of docs/design/frob/evidence-classes.md section 11 is implemented and covered by tests, with the error codes and breadcrumbs the design names."
bound = true

[[acceptance]]
text = "frob check and the existing test suite stay green; the slice adds no gate to the required CI path."
bound = true
+++

Evidence class: derive it from a record, read provider `commit`, print it per criterion in `ticket show`, the brief and `evidence list`

Slice EC1 of the plan in docs/design/frob/evidence-classes.md (section 11, slice plan; section numbers there give the detail).
