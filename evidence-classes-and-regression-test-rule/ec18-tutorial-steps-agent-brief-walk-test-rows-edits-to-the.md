+++
id = "01MAMTBVSQM1YMG06YVNHFBP7T"
title = "EC18: Tutorial steps, agent brief, walk-test rows, edits to the sibling design pages"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAMTB76B4XGMP317ZCTG18WY"
reporter = "lognd"
created = "2026-12-24T20:02:33Z"
updated = "2026-12-24T20:02:33Z"
idempotency_key = "ec-18"

[[links]]
kind = "blocked-by"
target = "01MAMTBS2DWCGD9Y81QJD9KGJA"

[[acceptance]]
text = "The behavior in the EC18 row of docs/design/frob/evidence-classes.md section 11 is implemented and covered by tests, with the error codes and breadcrumbs the design names."
bound = false

[[acceptance]]
text = "frob check and the existing test suite stay green; the slice adds no gate to the required CI path."
bound = false
+++

Tutorial steps, agent brief, walk-test rows, edits to the sibling design pages

Slice EC18 of the plan in docs/design/frob/evidence-classes.md (section 11, slice plan; section numbers there give the detail). Needs: EC14.
