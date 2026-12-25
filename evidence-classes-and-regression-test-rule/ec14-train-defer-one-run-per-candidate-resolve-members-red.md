+++
id = "01MAMTBS2DWCGD9Y81QJD9KGJA"
title = "EC14: Train: `--defer`, one run per candidate, resolve members, red by test name, the `regression.patch` check"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAMTB76B4XGMP317ZCTG18WY"
reporter = "lognd"
created = "2026-12-24T20:02:30Z"
updated = "2026-12-25T02:39:57Z"
idempotency_key = "ec-14"

[[links]]
kind = "blocked-by"
target = "01MAMTBNNEKD7BRJSB81G4J6DE"

[[links]]
kind = "blocked-by"
target = "01MAMTBQPNCVPV8VXC7TCQMY59"

[[links]]
kind = "blocked-by"
target = "01MAMTBSRH0XM7FZAM6A9JS95F"

[[acceptance]]
text = "The behavior in the EC14 row of docs/design/frob/evidence-classes.md section 11 is implemented and covered by tests, with the error codes and breadcrumbs the design names."
bound = false

[[acceptance]]
text = "frob check and the existing test suite stay green; the slice adds no gate to the required CI path."
bound = false
+++

Train: `--defer`, one run per candidate, resolve members, red by test name, the `regression.patch` check

Slice EC14 of the plan in docs/design/frob/evidence-classes.md (section 11, slice plan; section numbers there give the detail). Needs: EC9 EC12.
