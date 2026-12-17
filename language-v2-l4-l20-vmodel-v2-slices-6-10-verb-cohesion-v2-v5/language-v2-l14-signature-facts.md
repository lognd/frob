+++
id = "01MA2PVB77TS3D33QM2ZMPE4C4"
title = "language-v2 L14: Signature facts"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PT6WWD7NS2KGW2ARP70E1"
reporter = "lognd"
created = "2026-12-17T19:14:46Z"
updated = "2026-12-17T19:15:20Z"
idempotency_key = "e0-slice-L14"

[[links]]
kind = "blocked-by"
target = "01MA2PV3SK8MQZ4YKG9N9YHNBZ"

[[links]]
kind = "blocked-by"
target = "01MA2PVA8ZBPEC408WAPH3ZXZ9"

[[acceptance]]
text = "FV bank row 5"
bound = false

[[acceptance]]
text = "Per language one leak and one honest twin"
bound = false

[[acceptance]]
text = "An unresolved type is never clean"
bound = false
+++

Slice L14 of docs/design/grimble/language-v2.md (section 10 slice table). Needs: L6, L13 (lane).

FLOW010, FLOW011 (a) to (c)
