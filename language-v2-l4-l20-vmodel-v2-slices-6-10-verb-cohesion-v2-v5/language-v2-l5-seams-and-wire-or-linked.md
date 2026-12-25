+++
id = "01MA2PV2Y2V9H62AHATBXQZN6Z"
title = "language-v2 L5: Seams, and wire or linked"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PT6WWD7NS2KGW2ARP70E1"
reporter = "lognd"
created = "2026-12-17T19:14:38Z"
updated = "2026-12-25T01:27:58Z"
idempotency_key = "e0-slice-L5"

[[links]]
kind = "blocks"
target = "01MA5Q7EBJYZKEX23T5HQDM8HT"

[[links]]
kind = "blocks"
target = "01MA5VEXCR9BQPCNGZMXKKZE1B"

[[links]]
kind = "blocks"
target = "01MA7668AFTXSQX5JPG4QAHTQG"

[[links]]
kind = "blocks"
target = "01MA781YQY7G2FHJ3T72VK0NDP"

[[links]]
kind = "blocks"
target = "01MA7EE2T7SXFP40FYB4CKTWQG"

[[links]]
kind = "blocks"
target = "01MAD0CKDCFCNVZ7PWS0TD864E"

[[links]]
kind = "blocks"
target = "01MAD3ZRHRYJNSXF54DKB870B6"

[[acceptance]]
text = "FV bank row 1 (snapshot)"
bound = false

[[acceptance]]
text = "Every unused operand found"
bound = false

[[acceptance]]
text = "Replacing a call edge by a gap never yields `linked`"
bound = false
+++

Slice L5 of docs/design/grimble/language-v2.md (section 10 slice table). Needs: L3, L4; LK K1 for data-class links (without it such a crossing is `wire (unresolved)`).

`only`, `surface`, SYS014 with route lines, FLOW008, FLOW009; evidence and boundary ends from the crossing; the derived fact of DG 5
