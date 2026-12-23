+++
id = "01M9NNFM7G899M2EK36JK7VMHS"
title = "requeue silently leaves the worktree, branch and uncommitted files; E-LEASE-HELD names a ULID and only says wait"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MAGAR1Q8HHMK4RHBMC5F8954"
reporter = "lognd"
created = "2026-12-12T17:40:46Z"
updated = "2026-12-23T03:37:43Z"

[[acceptance]]
text = "Given a requeued ticket, when requeue succeeds, then the output states what remains of the worktree and branch"
bound = false

[[acceptance]]
text = "Given a held lease, when E-LEASE-HELD is raised, then it names the holder handle and the requeue and wait options"
bound = false
+++

requeue --reason prints the released lease only; the worktree under the -wt directory, the branch and an uncommitted file stay, and a later frob work reuses them, none of which the output states. E-LEASE-HELD says 'ticket <full ULID> is leased ... overlap: src/main.rs and src/**' with remedy 'wait for lease holder ... then rerun', without the handle, frob requeue, or the --wait option. Also frob land left a registered detached worktree named land-checkout in the worktree list. Pilot 2026-12g finding 12.
