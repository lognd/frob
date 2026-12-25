+++
id = "01M9NNFM7G899M2EK36JK7VMHS"
title = "ticket release says what remains of worktree and branch"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MAGAR1Q8HHMK4RHBMC5F8954"
reporter = "lognd"
created = "2026-12-12T17:40:46Z"
updated = "2026-12-25T14:46:32Z"

[[acceptance]]
text = "After a release the output states what remains of the worktree, its uncommitted files and the try branch, and E-LEASE-HELD (two tickets in one checkout) names the handle and release"
bound = false
+++

`requeue` is now `ticket release K`; file leases go.

Why this text is new: FL16 renames requeue and keeps E-LEASE-HELD only for one checkout. Decided in FL16, FL23 (docs/design/shared/open-points-2026-12/04-frob.md#fl16, #fl23). The old text stands in the history of this ticket.
