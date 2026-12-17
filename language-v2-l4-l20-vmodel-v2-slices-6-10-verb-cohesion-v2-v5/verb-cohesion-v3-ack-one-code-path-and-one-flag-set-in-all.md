+++
id = "01MA2PVJQ172TPRGR2VZ4M0SSZ"
title = "verb cohesion V3: `ack` one code path and one flag set in all three; `approve` shell over IA (`accept-review`, `ack --grants` removed)"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2PT6WWD7NS2KGW2ARP70E1"
reporter = "lognd"
created = "2026-12-17T19:14:54Z"
updated = "2026-12-17T21:53:51Z"
idempotency_key = "e0-slice-V3"

[[acceptance]]
text = "ack has one code path and one flag set in frob, grimble and crunk"
bound = false

[[acceptance]]
text = "approve is a shell over the independent-approval reviewer path; accept-review and ack --grants are removed"
bound = false
+++

Slice V3 of docs/design/shared/verb-cohesion.md. Needs: IA reviewer path.
