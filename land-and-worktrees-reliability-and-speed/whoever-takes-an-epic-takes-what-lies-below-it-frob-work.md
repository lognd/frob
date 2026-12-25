+++
id = "01M1WJMD5GVZZHKDJRBRR15A7Z"
title = "Whoever takes an epic takes what lies below it (`frob work EPIC`)"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAGAR1Q8HHMK4RHBMC5F8954"
reporter = "human"
created = "2026-09-07T00:00:00Z"
updated = "2026-12-25T14:49:06Z"
aliases = ["T-4272"]
labels = ["v1-cluster:F2", "triage:accepted"]

[[links]]
kind = "blocked-by"
target = "01MAPT905878VPJXAJ6A4ARQGS"

[[acceptance]]
text = "The line `passed over: 10 tickets of epic ..` of FL16 is a test with two clones"
bound = false

[[acceptance]]
text = "A ticket taken by its name is never refused, but below somebody else's epic `frob work K` asks GitHub first, its claim names the epic's claim and how long that had been idle, and without an answer this one call is refused"
bound = false

[[acceptance]]
text = "Claims that the holder makes below the epic repeat its number, and only pushes to such tries keep it alive"
bound = false

[[acceptance]]
text = "After the idle time it has ended without anything being written, and `frob work EPIC` works as if it were free"
bound = false

[[acceptance]]
text = "The number stands in the git folder that all worktrees of the clone share"
bound = false

[[acceptance]]
text = "`--steal` and `ticket release` work as for a ticket"
bound = false

[[acceptance]]
text = "`ticket show EPIC` says who works on what below it"
bound = false

[[acceptance]]
text = "`sync` deletes the branch when the epic closes"
bound = false
+++

A claim on `try/EPIC`, a branch that never holds code. In other clones `--next` passes over the open tickets of that epic, later ones too, and says so. The owner's recorded decisions stand: the claim covers the subtree, it never blocks work on one's own machine, and who owns what is read from branches. This is a task now, no epic. Needs F09 (~A4ARQGS). See FL16.

Why this text is new: FL16, as the owner decided. Decided in FL16 (docs/design/shared/open-points-2026-12/04-frob.md#fl16). The old text stands in the history of this ticket.
