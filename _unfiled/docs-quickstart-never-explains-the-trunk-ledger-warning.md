+++
id = "01M9NGVZB09QZP688ZHKE06YDW"
title = "docs: quickstart never explains the trunk-ledger warning emitted inside a ticket worktree"
type = "bug"
category = "todo"
priority = "medium"
points = 1
reporter = "lognd"
created = "2026-12-12T16:20:08Z"
updated = "2026-12-12T18:02:54Z"
+++

Reproduced in docs/guides/quickstart.md flow: ticket show and ticket fragment inside the ticket worktree print 'ticket ledger: reading and committing to refs/heads/main (ref_mode = trunk) while ticket/N is checked out; tickets and edits on ticket/N are invisible here'. The quickstart never mentions or explains it.
