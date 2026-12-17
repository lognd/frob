+++
id = "01MA2PVF2BZ81650X16S9V9WG2"
title = "language-v2 L18: Flow doubles"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PT6WWD7NS2KGW2ARP70E1"
reporter = "lognd"
created = "2026-12-17T19:14:50Z"
updated = "2026-12-17T19:15:26Z"
idempotency_key = "e0-slice-L18"

[[links]]
kind = "blocked-by"
target = "01MA2PV9ARXV9V2ETDZVE9XNWA"

[[links]]
kind = "blocked-by"
target = "01MA2PVC2B4RC2CTT33347FDQ4"

[[acceptance]]
text = "DG bank rows 9 and 10"
bound = false

[[acceptance]]
text = "A contract change stales the double"
bound = false
+++

Slice L18 of docs/design/grimble/language-v2.md (section 10 slice table). Needs: L12, L15 (lane); EF slice 6.

`stands_for FLOW`, `for outage`, FLOW017, two VMOD021 reasons, the recording pin
