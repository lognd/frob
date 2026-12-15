+++
id = "01M9NNEE940FY8GG0M8DTWN9WW"
title = "frob test inside a leased ticket worktree should default --base to the lease's pinned base"
type = "task"
category = "done"
outcome = "fixed"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-12T17:40:07Z"
updated = "2026-12-15T15:38:14Z"
labels = ["no-criteria"]

[[acceptance]]
text = "Given a leased ticket worktree, when frob test runs without --base, then it uses the lease's pinned base and says which base it used"
bound = false
+++

In the worktree frob work created, frob test fails E-USAGE 'test needs --base <ref> (or --all)' although the lease pins the base (lease widen documents 'the lease pinned base'). Default to it and say which base was used. Pilot 2026-12g finding 2.
