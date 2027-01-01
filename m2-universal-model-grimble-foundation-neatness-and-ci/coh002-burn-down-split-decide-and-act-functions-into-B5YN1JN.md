+++
id = "01MB853VFAF26V6THZEB5YN1JN"
title = "COH002 burn-down: split decide-and-act functions into decision and effect units (batch coh2e)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01M4CXSN7VTEYX5AVSZVDX2WPZ"
reporter = "lognd"
created = "2027-01-01T08:15:59Z"
updated = "2027-01-01T13:54:12Z"
labels = ["no-story"]
scope = ["crates/frob-land/src/land.rs", "crates/frob-land/src/train_close.rs", "crates/frob-land/src/lock.rs", "crates/frob-lease/src/store.rs", "crates/frob-worktree/src/gc/jail.rs", "crates/gob-git/src/ledger.rs"]

[[acceptance]]
text = "Given the touched functions in frob-land, frob-lease, frob-worktree and gob-git, when they run, then behaviour is unchanged and each decision is separate from its effect"
bound = true
+++

## Start here

Behaviour-preserving splits of decide-and-act functions (COH002): base advance and train fast-forward, conflicted-merge abort, gc removal, waiting-record release, land watchdog stall release, lease and waiter reaping, checkout file removal. Style: see the batch coh2b commit. Touched files are in scope.

No story: standalone COH002 burn-down batch, no owning story (the parent is an epic).
