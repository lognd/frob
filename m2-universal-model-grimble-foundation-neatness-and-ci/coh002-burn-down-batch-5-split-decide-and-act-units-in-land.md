+++
id = "01MB8AH2D68XEKWGDJ3KV9NR8N"
title = "COH002 burn-down batch 5: split decide-and-act units in land, worktree, ledger, agent, release and config code"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01M4CXSN7VTEYX5AVSZVDX2WPZ"
reporter = "lognd"
created = "2027-01-01T09:50:35Z"
updated = "2027-01-01T13:53:54Z"
labels = ["no-story"]
scope = ["crates/frob-land/src/land.rs", "crates/frob-land/src/lock.rs", "crates/frob-worktree/src/work.rs", "crates/frob-ledger/src/index.rs", "crates/frob-ledger/src/branch.rs", "crates/frob/src/agent/engine.rs", "crates/frob/src/config_adoption.rs", "crates/frob/src/ticket/doctor_gate.rs", "crates/frob-release/src/skeleton.rs"]

[[acceptance]]
text = "Given the listed functions, When each is split into a decision helper and an effect helper, Then behaviour is unchanged and the existing tests pass"
bound = true
+++

## Start here

Batch 5 of the COH002 (decision-with-effects) burn-down. Each listed function has its decision moved into a small pure helper and its effect into another; behaviour is unchanged. Sites: detach_worktree (frob-land land.rs), LandLock drop (lock.rs), link_build_dir and exclude_line (frob-worktree work.rs), Index::open, pin_eol, write_planned, declare, write_baseline, skeleton write.
