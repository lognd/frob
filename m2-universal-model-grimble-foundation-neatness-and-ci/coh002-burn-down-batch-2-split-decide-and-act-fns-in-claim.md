+++
id = "01MB7ZX9AS8ZNY1029N0CWEXPW"
title = "COH002 burn-down batch 2: split decide-and-act fns in claim evict, idle-agent evict, observation saves, gc branch delete and coverage setup"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01M4CXSN7VTEYX5AVSZVDX2WPZ"
reporter = "lognd"
created = "2027-01-01T06:45:01Z"
updated = "2027-01-01T13:54:06Z"
labels = ["no-story"]
scope = ["crates/frob-worktree/src/**", "crates/frob-evidence/src/**"]

[[acceptance]]
text = "Given the listed fns, When COH002 runs over crates/frob-worktree and crates/frob-evidence, Then each decision is separate from its effect and behaviour and tests are unchanged"
bound = true
+++

## Start here

Follow commit 54598f1c925 (batch 1): decision separated from effect via small helper units, with a frob:ticket comment above each changed fn. Targets: evict_claim_confirming (claim_evict.rs), evict_one_idle_agent (next.rs), observed-claims saves (claim_observe.rs, claim_notice.rs), gc worktree branch delete (gc/worktrees.rs), gc stamp save (gc/pass.rs), coverage out dir setup (coverage/mod.rs).
