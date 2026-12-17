+++
id = "01MA2PV21YKH2PC4449YNDP2B4"
title = "language-v2 L4: Earned and acyclic"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MA2PT6WWD7NS2KGW2ARP70E1"
reporter = "lognd"
created = "2026-12-17T19:14:37Z"
updated = "2026-12-17T21:40:51Z"
idempotency_key = "e0-slice-L4"

[[acceptance]]
text = "FV bank rows 3 and 7"
bound = false

[[acceptance]]
text = "A gap edge turns FLOW006 into Unresolved"
bound = false

[[acceptance]]
text = "The cheapest cut is stable under edge reordering"
bound = false
+++

Slice L4 of docs/design/grimble/language-v2.md (section 10 slice table). Needs: L2.

The crossing table; FLOW006, FLOW007
