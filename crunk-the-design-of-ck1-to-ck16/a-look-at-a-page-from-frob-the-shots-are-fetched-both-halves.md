+++
id = "01MAPTB6XTTCPY9PE90VDNQY6D"
title = "A look at a page from frob: the shots are fetched, both halves of the packet are joined"
type = "story"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2PT9FREMZ9KWERVWS4T09B"
reporter = "lognd"
created = "2026-12-25T14:40:41Z"
updated = "2026-12-25T14:40:41Z"
idempotency_key = "open-2026-12-C30"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/frob/**", "crates/gob-lock/**", "crates/crunk-spec/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT93DJVK929RATQVPRDXWY"

[[links]]
kind = "blocked-by"
target = "01MAPTA0V0W7QSKGP3PDC6EE48"

[[links]]
kind = "blocked-by"
target = "01MAPTB30MZZZCE1PWA2NJJ9RN"

[[acceptance]]
text = "frob joins grimble's half of the packet (step, outcomes, views before and after) and crunk's half; both come in the document between the programs (F31 (~VPRDXWY))"
bound = false

[[acceptance]]
text = "`approve page:` calls `frob test fetch` for the shots; shots of another commit are refused"
bound = false

[[acceptance]]
text = "`baseline adopt` writes the present views with the fingerprint of their pictures (`page:basket.filled = b3:77e0`); another picture is a new finding, and the line goes with the first yes"
bound = false

[[acceptance]]
text = "A view that nobody changed since the last yes is carried over by `frob sync` when the comparison of the full run finds nothing"
bound = false
+++

C21 (~2NJJ9RN) brings the question and crunk's half. Where frob is used the reviewer types one command, `frob approve page:NAME.VIEW --review`, and the answer goes into the ledger.

Decided in CK10, FL21 (docs/design/shared/open-points-2026-12/01-crunk.md#ck10; docs/design/shared/open-points-2026-12/04-frob.md#fl21). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key C30.

no-story: the story behind it is the decision page; this ticket builds one part of it.
