+++
id = "01MAMTBRC743WJYJW76RB1K4R0"
title = "EC13: Reviewed waiver: `waiver_review`, subject class `waiver`, W1 and W2"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAMTB76B4XGMP317ZCTG18WY"
reporter = "lognd"
created = "2026-12-24T20:02:30Z"
updated = "2026-12-24T20:02:30Z"
idempotency_key = "ec-13"

[[links]]
kind = "blocked-by"
target = "01MAMTBJ8H9FENRB8E0AP6H2TT"

[[links]]
kind = "blocked-by"
target = "01MAMTBQ1PC6MBZYSX7N3R3DHS"

[[acceptance]]
text = "The behavior in the EC13 row of docs/design/frob/evidence-classes.md section 11 is implemented and covered by tests, with the error codes and breadcrumbs the design names."
bound = false

[[acceptance]]
text = "frob check and the existing test suite stay green; the slice adds no gate to the required CI path."
bound = false
+++

Reviewed waiver: `waiver_review`, subject class `waiver`, W1 and W2

Slice EC13 of the plan in docs/design/frob/evidence-classes.md (section 11, slice plan; section numbers there give the detail). Needs: EC4 EC11.
