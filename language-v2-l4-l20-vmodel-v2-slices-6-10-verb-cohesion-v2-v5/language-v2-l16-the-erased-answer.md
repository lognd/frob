+++
id = "01MA2PVD4E45VKTQEFBEP1XWHZ"
title = "language-v2 L16: The erased answer"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PT6WWD7NS2KGW2ARP70E1"
reporter = "lognd"
created = "2026-12-17T19:14:48Z"
updated = "2026-12-17T19:15:23Z"
idempotency_key = "e0-slice-L16"

[[links]]
kind = "blocked-by"
target = "01MA2PV7HWX4G684M83DCYPHRS"

[[links]]
kind = "blocked-by"
target = "01MA2PVC2B4RC2CTT33347FDQ4"

[[acceptance]]
text = "A Must delete in a bound unit answers"
bound = false

[[acceptance]]
text = "The same delete in an unbound unit does not"
bound = false

[[acceptance]]
text = "An open summary is Unresolved"
bound = false
+++

Slice L16 of docs/design/grimble/language-v2.md (section 10 slice table). Needs: L15, L10 (lane); SP slice 0.

Delete uses in effect summaries, pack `erase` rows
