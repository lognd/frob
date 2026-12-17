+++
id = "01MA2PV9ARXV9V2ETDZVE9XNWA"
title = "language-v2 L12: Outage"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PT6WWD7NS2KGW2ARP70E1"
reporter = "lognd"
created = "2026-12-17T19:14:44Z"
updated = "2026-12-17T19:15:17Z"
idempotency_key = "e0-slice-L12"

[[links]]
kind = "blocked-by"
target = "01MA2PV2Y2V9H62AHATBXQZN6Z"

[[links]]
kind = "blocked-by"
target = "01MA2PV3SK8MQZ4YKG9N9YHNBZ"

[[links]]
kind = "blocked-by"
target = "01MA2PV6R9PV9M98M2T090RBRY"

[[acceptance]]
text = "DG bank rows 1 to 3 (snapshot)"
bound = false

[[acceptance]]
text = "An undecided variant with an `ok` arm is CLAIM003, never Holds"
bound = false

[[acceptance]]
text = "The FLOW012 fix line parses"
bound = false
+++

Slice L12 of docs/design/grimble/language-v2.md (section 10 slice table). Needs: L5, L6, L9.

Both `survives` forms, outage variants, the node-level lean, `at-start`, FLOW008 `outage`, FLOW012, approval of a widened list, `explain outage`
