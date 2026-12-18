+++
id = "01MA2PVJQ172TPRGR2VZ4M0SSZ"
title = "verb cohesion V3: `ack` one code path and one flag set in all three; `approve` shell over IA (`accept-review`, `ack --grants` removed)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MA2PT6WWD7NS2KGW2ARP70E1"
reporter = "lognd"
created = "2026-12-17T19:14:54Z"
updated = "2026-12-18T07:23:00Z"
idempotency_key = "e0-slice-V3"

[[acceptance]]
text = "approve is a shell over the independent-approval reviewer path; accept-review and ack --grants are removed"
bound = true

[[acceptance]]
text = "ack has one flag set (--all, --reason; grimble adds --rename) in frob and grimble, and crunk's ack verdict became approve (amended: shipped commit a380f77e80 records that crunk has no ack verb)"
bound = true
+++

Slice V3 of docs/design/shared/verb-cohesion.md. Needs: IA reviewer path.
