+++
id = "01MBB329DC7KY9J2BJBGXCRCR2"
title = "Split COH001 units lower_expr and the DECL002/MDL006 test"
type = "chore"
category = "todo"
priority = "medium"
points = 1
reporter = "lognd"
created = "2027-01-02T11:37:54Z"
updated = "2027-01-02T11:37:54Z"
labels = ["standalone"]

[[acceptance]]
text = "Given where_claim.rs lower_expr, when frob check runs, then no COH001 is reported for it and lowering behaves as before"
bound = false

[[acceptance]]
text = "Given where_expr.rs tests, when frob check runs, then each test covers one job"
bound = false
+++

Standalone: CI run 53285362941 COH001 failures; no parent story
