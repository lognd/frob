+++
id = "01MA2PVC2B4RC2CTT33347FDQ4"
title = "language-v2 L15: Rest and erasure"
type = "task"
category = "done"
outcome = "duplicate"
priority = "medium"
points = 3
parent = "01MA2PT6WWD7NS2KGW2ARP70E1"
reporter = "lognd"
created = "2026-12-17T19:14:47Z"
updated = "2026-12-25T01:30:32Z"
idempotency_key = "e0-slice-L15"

[[links]]
kind = "duplicates"
target = "01MA7EE2T7SXFP40FYB4CKTWQG"

[[acceptance]]
text = "DG bank rows 4 and 5"
bound = false

[[acceptance]]
text = "A `declassify` boundary removes the node from the closure"
bound = false

[[acceptance]]
text = "Deleting `erases` gives `no-erasure`"
bound = false
+++

Slice L15 of docs/design/grimble/language-v2.md (section 10 slice table). Needs: L5, L12 (lane); DS D1; DF 8 item 1 for `held`.

The rest closure, `erases`, FLOW013 with the answers `expires`, `held`, external; `explain rest`
