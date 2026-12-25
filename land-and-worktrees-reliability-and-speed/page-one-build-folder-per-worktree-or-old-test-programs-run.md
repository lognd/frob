+++
id = "01MA2NMPDWAK4M47X81MARXY0C"
title = "Page: one build folder per worktree, or old test programs run"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAGAR1Q8HHMK4RHBMC5F8954"
reporter = "lognd"
created = "2026-12-17T18:53:40Z"
updated = "2026-12-25T14:41:08Z"
+++

Shared target dir across worktrees leaves stale test binaries; wanted a frob-side check or doc note, plus a lint for more than N integration test files per crate (each links separately). Source: lithos mails 20261216T215358Z and 20261215T093613Z.
