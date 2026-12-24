+++
id = "01MAMTBJ8H9FENRB8E0AP6H2TT"
title = "EC4: Reviewer attestation: `evidence add --provider attestation --review` through `gob_review` (A1 to A4), `by = agent:NAME`, doctor accepts it"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAMTB76B4XGMP317ZCTG18WY"
reporter = "lognd"
created = "2026-12-24T20:02:23Z"
updated = "2026-12-24T20:02:23Z"
idempotency_key = "ec-4"

[[links]]
kind = "blocked-by"
target = "01MAMTBFS5A87D0J5YXF6ZD24X"

[[acceptance]]
text = "The behavior in the EC4 row of docs/design/frob/evidence-classes.md section 11 is implemented and covered by tests, with the error codes and breadcrumbs the design names."
bound = false

[[acceptance]]
text = "frob check and the existing test suite stay green; the slice adds no gate to the required CI path."
bound = false
+++

Reviewer attestation: `evidence add --provider attestation --review` through `gob_review` (A1 to A4), `by = agent:NAME`, doctor accepts it

Slice EC4 of the plan in docs/design/frob/evidence-classes.md (section 11, slice plan; section numbers there give the detail). Needs: EC1.
