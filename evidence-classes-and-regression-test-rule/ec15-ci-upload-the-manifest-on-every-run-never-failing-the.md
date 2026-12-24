+++
id = "01MAMTBSRH0XM7FZAM6A9JS95F"
title = "EC15: CI: upload the manifest on every run (never failing the job), `frob test fetch`, the comparison in `remote refresh`"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAMTB76B4XGMP317ZCTG18WY"
reporter = "lognd"
created = "2026-12-24T20:02:31Z"
updated = "2026-12-24T20:02:31Z"
idempotency_key = "ec-15"

[[links]]
kind = "blocked-by"
target = "01MAMTBNNEKD7BRJSB81G4J6DE"

[[acceptance]]
text = "The behavior in the EC15 row of docs/design/frob/evidence-classes.md section 11 is implemented and covered by tests, with the error codes and breadcrumbs the design names."
bound = false

[[acceptance]]
text = "frob check and the existing test suite stay green; the slice adds no gate to the required CI path."
bound = false
+++

CI: upload the manifest on every run (never failing the job), `frob test fetch`, the comparison in `remote refresh`

Slice EC15 of the plan in docs/design/frob/evidence-classes.md (section 11, slice plan; section numbers there give the detail). Needs: EC9.
