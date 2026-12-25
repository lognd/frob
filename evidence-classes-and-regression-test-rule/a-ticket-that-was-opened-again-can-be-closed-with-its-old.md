+++
id = "01MAPT8ZJ3HYWNXBJJGC27RA6M"
title = "A ticket that was opened again can be closed with its old proof"
type = "bug"
category = "todo"
priority = "high"
points = 3
parent = "01MAMTB76B4XGMP317ZCTG18WY"
reporter = "lognd"
created = "2026-12-25T14:39:28Z"
updated = "2026-12-25T14:39:28Z"
idempotency_key = "open-2026-12-F05"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/frob-ledger/**", "crates/frob-evidence/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT8QMJP4GTRJD6FC7ER33C"

[[acceptance]]
text = "A reopened bug without a new landing is `E-EVIDENCE-STALE-HEAD`, and the message names both commits"
bound = false

[[acceptance]]
text = "A result measured before the ticket was opened again proves nothing"
bound = false

[[acceptance]]
text = "It changes what the ledger stores: the number of FL17 goes up in this change, and the conversion comes with it"
bound = false
+++

Reopening is one event that carries the commit. Only work after that commit counts, and only results that hold it.

Decided in FL15 (docs/design/shared/open-points-2026-12/04-frob.md#fl15). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F05.

no-story: the story behind it is the decision page; this ticket builds one part of it.
