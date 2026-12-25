+++
id = "01MAPT9V5KCJ618748NE74AAYP"
title = "`ticket split K --criterion N`: what is ready may land"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAGAR2V3A5G3QWXKEM4AGEYB"
reporter = "lognd"
created = "2026-12-25T14:39:56Z"
updated = "2026-12-25T14:39:56Z"
idempotency_key = "open-2026-12-F06"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/frob-ledger/**", "crates/frob/src/ticket/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT8YYSBKG4C82DPSVKN680"

[[links]]
kind = "blocked-by"
target = "01MAPT9TJD3FFHP05NG3AJ7CTA"

[[acceptance]]
text = "What waited for K waits for both; K can land and close on the rest"
bound = false

[[acceptance]]
text = "To drop the child takes a yes, because a criterion would go"
bound = false

[[acceptance]]
text = "The evidence recorded for that criterion goes with it"
bound = false

[[acceptance]]
text = "It changes what the ledger stores: the number of FL17 goes up in this change, and the conversion comes with it"
bound = false

[[acceptance]]
text = "The child needs the stricter of two: what its own type and points ask, and what K asked on that day. `ticket show` says `needs a reviewer: split from K7Q2HM4 (5 points)`, read from the link `split-from` and the ledger"
bound = false

[[acceptance]]
text = "Only `ticket split` writes the link `split-from`; `ticket link` and `ticket unlink` refuse it"
bound = false
+++

The criterion moves, word for word, into a child with the same type and parent, and `--reason` says why. 0QJJYKA becomes this.

Words: ticket split.

Decided in FL15 (docs/design/shared/open-points-2026-12/04-frob.md#fl15). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F06.

no-story: the story behind it is the decision page; this ticket builds one part of it.
