+++
id = "01MA2PV4N0EPYPBHTPEYSC7B5K"
title = "language-v2 L7: Derive, do not write"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MA2PT6WWD7NS2KGW2ARP70E1"
reporter = "lognd"
created = "2026-12-17T19:14:40Z"
updated = "2026-12-17T19:14:40Z"
idempotency_key = "e0-slice-L7"

[[acceptance]]
text = "`flows.grmb` loses 17 lines and reports the same nodes"
bound = false

[[acceptance]]
text = "A two-flow fixture demands `via`"
bound = false
+++

Slice L7 of docs/design/grimble/language-v2.md (section 10 slice table). Needs: L2, L3.

`in node` from `owns`; hop to flow, `via`, X1; SYS016 to Error
