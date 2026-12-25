+++
id = "01M7EXVJVC1J2PKK9233G1ARNS"
title = "`fmt` leaves the outcome lines where they are"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-11-15T06:21:02Z"
updated = "2026-12-25T14:41:08Z"
labels = ["no-story"]

[[acceptance]]
text = "fmt output keeps a documented arm order"
bound = false

[[acceptance]]
text = "fmt is idempotent in a test"
bound = false
+++

Audit: ~/projects/frob-audit2-grimble.md L2. fmt sorts arms alphabetically so the error arm precedes ok. Remedy: sort ok first or keep author order and document in SPEC 9.6. Crate: grimble-model printer.
