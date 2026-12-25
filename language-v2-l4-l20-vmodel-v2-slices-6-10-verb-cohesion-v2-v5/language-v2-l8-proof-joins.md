+++
id = "01MA2PV5WKHFWG8GJ2A0EM6VP1"
title = "language-v2 L8: proof joins (satisfies from flow, claim, boundary)"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MA2PT6WWD7NS2KGW2ARP70E1"
reporter = "lognd"
created = "2026-12-17T19:14:41Z"
updated = "2026-12-25T14:41:08Z"
idempotency_key = "e0-slice-L8"

[[links]]
kind = "blocked-by"
target = "01MA2PV3SK8MQZ4YKG9N9YHNBZ"

[[acceptance]]
text = "CO 8 row 8: `r_herm_1` reads the claim's verdict"
bound = false

[[acceptance]]
text = "An Unresolved claim gives VMOD004"
bound = false
+++

Slice L8 of docs/design/grimble/language-v2.md (section 10 slice table). Needs: L6.

`satisfies` from a flow, claim or boundary; the states `owed`, `cited`, `passing`; "holder" in output
