+++
id = "01MB88TM8CFQR2MGHK2ZGZ375X"
title = "COV001 burn-down batch 7: behaviour tests for mirror and pm public fns"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
reporter = "lognd"
created = "2027-01-01T09:20:51Z"
updated = "2027-01-01T14:06:35Z"
labels = ["no-story", "standalone"]
scope = ["crates/frob-mirror/src/**", "crates/frob-pm/src/**"]

[[acceptance]]
text = "Given public fns in frob-mirror and frob-pm without a reaching test, When the batch lands, Then each has a behavioural test carrying a frob:tests marker"
bound = true
+++

## Start here

See crates/frob-mirror/src/blind.rs, marker.rs, plan.rs and crates/frob-pm/src/cycle/lifecycle.rs, merge.rs; add tests only.

Standalone: test-coverage burn-down for public fns, no owning story
