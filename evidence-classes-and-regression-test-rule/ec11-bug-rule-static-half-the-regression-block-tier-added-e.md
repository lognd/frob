+++
id = "01MAMTBQ1PC6MBZYSX7N3R3DHS"
title = 'EC11: Bug rule, static half: the `[regression]` block, tier `added`, `E-DONE-REGRESSION-MISSING`, `--no-regression KIND`; ships with `regression = "added"`'
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAMTB76B4XGMP317ZCTG18WY"
reporter = "lognd"
created = "2026-12-24T20:02:28Z"
updated = "2026-12-24T20:02:28Z"
idempotency_key = "ec-11"

[[links]]
kind = "blocked-by"
target = "01MAMTBM969N4SD4CW62M8SCPG"

[[acceptance]]
text = "The behavior in the EC11 row of docs/design/frob/evidence-classes.md section 11 is implemented and covered by tests, with the error codes and breadcrumbs the design names."
bound = false

[[acceptance]]
text = "frob check and the existing test suite stay green; the slice adds no gate to the required CI path."
bound = false
+++

Bug rule, static half: the `[regression]` block, tier `added`, `E-DONE-REGRESSION-MISSING`, `--no-regression KIND`; ships with `regression = "added"`

Slice EC11 of the plan in docs/design/frob/evidence-classes.md (section 11, slice plan; section numbers there give the detail). Needs: EC7.
