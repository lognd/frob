+++
id = "01M9NGVZB09QZP688ZHKE06YDW"
title = "docs: quickstart never explains the trunk-ledger warning emitted inside a ticket worktree"
type = "bug"
category = "todo"
priority = "medium"
points = 1
parent = "01MAGAR1Q8HHMK4RHBMC5F8954"
reporter = "lognd"
created = "2026-12-12T16:20:08Z"
updated = "2026-12-23T03:14:32Z"
+++

Reproduced in docs/guides/quickstart.md flow: ticket show and ticket fragment inside the ticket worktree print 'ticket ledger: reading and committing to refs/heads/main (ref_mode = trunk) while ticket/N is checked out; tickets and edits on ticket/N are invisible here'. The quickstart never mentions or explains it.
