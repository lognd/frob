+++
id = "01MA5508ATAGFPBCYW8558FC21"
title = "land train: visible sub-stage, progress while waiting, early ticket-rule refusals"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAGAR1Q8HHMK4RHBMC5F8954"
reporter = "lognd"
created = "2026-12-18T18:00:36Z"
updated = "2026-12-23T17:42:08Z"
labels = ["standalone"]

[[acceptance]]
text = "land --status shows the running child process and sub-stage; --wait/--enqueue-only prints progress while blocked; a timed-out grimble graph during land names itself and the bound; ticket-rule refusals are reported before the lock wait; gc-jail path warnings are not printed on every land"
bound = false
+++

Standalone: land train feedback from a peer team
