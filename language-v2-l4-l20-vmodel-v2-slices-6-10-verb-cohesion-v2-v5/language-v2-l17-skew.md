+++
id = "01MA2PVE3PG10GEQT5VN2WN44E"
title = "language-v2 L17: Skew"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PT6WWD7NS2KGW2ARP70E1"
reporter = "lognd"
created = "2026-12-17T19:14:49Z"
updated = "2026-12-17T19:15:24Z"
idempotency_key = "e0-slice-L17"

[[links]]
kind = "blocked-by"
target = "01MA2PVA8ZBPEC408WAPH3ZXZ9"

[[acceptance]]
text = "DG bank row 6"
bound = false

[[acceptance]]
text = "A defaulted member is clean"
bound = false

[[acceptance]]
text = "Binding-rules 6.6 loses its Warn paragraph"
bound = false
+++

Slice L17 of docs/design/grimble/language-v2.md (section 10 slice table). Needs: L13; ticket ~6ZD3259.

FLOW015, the window `accept`
