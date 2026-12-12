+++
id = "01M9NNEE940FY8GG0M8DTWN9WW"
title = "frob test inside a leased ticket worktree should default --base to the lease's pinned base"
type = "story"
category = "todo"
priority = "medium"
reporter = "lognd"
created = "2026-12-12T17:40:07Z"
updated = "2026-12-12T17:40:07Z"
+++

In the worktree frob work created, frob test fails E-USAGE 'test needs --base <ref> (or --all)' although the lease pins the base (lease widen documents 'the lease pinned base'). Default to it and say which base was used. Pilot 2026-12g finding 2.
