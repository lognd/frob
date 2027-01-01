+++
id = "01MB7YCENPX7Z6T4RXPV85K8FE"
title = "COH002 burn-down: split decide-and-act functions into decision and effect units (batch coh2b)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01M4CXSN7VTEYX5AVSZVDX2WPZ"
reporter = "lognd"
created = "2027-01-01T06:18:21Z"
updated = "2027-01-01T13:54:56Z"
labels = ["no-story"]
scope = ["crates/frob-evidence/src/commit/prove.rs", "crates/frob-land/src/**", "crates/frob-worktree/src/claim_reclaim.rs", "crates/frob-worktree/src/claim_restore.rs"]

[[acceptance]]
text = "Given the touched functions in frob-land, frob-worktree and frob-evidence, when they run, then behaviour is unchanged and each decision is separate from its effect"
bound = true
+++
