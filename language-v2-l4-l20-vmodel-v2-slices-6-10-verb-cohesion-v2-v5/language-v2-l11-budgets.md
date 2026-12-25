+++
id = "01MA2PV8E3SNAFGB1Q95AF28J4"
title = "language-v2 L11: Budgets"
type = "task"
category = "done"
outcome = "wont-fix"
priority = "medium"
points = 2
parent = "01MA2PT6WWD7NS2KGW2ARP70E1"
reporter = "lognd"
created = "2026-12-17T19:14:44Z"
updated = "2026-12-25T01:23:25Z"
idempotency_key = "e0-slice-L11"

[[links]]
kind = "blocked-by"
target = "01MA2PV2Y2V9H62AHATBXQZN6Z"

[[links]]
kind = "blocked-by"
target = "01MA2PV3SK8MQZ4YKG9N9YHNBZ"

[[acceptance]]
text = "FV bank row 8"
bound = false

[[acceptance]]
text = "Two writer flows over a bound of 1 is CLAIM001"
bound = false

[[acceptance]]
text = "A bound above the count is FLOW008"
bound = false
+++

Slice L11 of docs/design/grimble/language-v2.md (section 10 slice table). Needs: L5, L6.

`fan_out`, `fan_in`, `units_used`, `writers`; slack
