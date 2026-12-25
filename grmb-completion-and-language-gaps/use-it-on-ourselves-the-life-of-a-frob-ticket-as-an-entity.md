+++
id = "01MAN770EY6TJPY3QDC9ZA9G93"
title = "Use it on ourselves: the life of a frob ticket as an `entity`"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-24T23:47:06Z"
updated = "2026-12-25T14:48:57Z"
idempotency_key = "review-2026-12-N14"
labels = ["no-story"]
scope = ["design/**", "crates/frob/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT8ZJ3HYWNXBJJGC27RA6M"

[[acceptance]]
text = "ENT003 to ENT007 are clean without an accept"
bound = false

[[acceptance]]
text = "`moves_proposal` has one outcome for accepted and one for declined (today one `ok`)"
bound = false

[[acceptance]]
text = "Closing a ticket twice has an outcome (the code has it: crates/frob/src/ticket/write.rs:1219)"
bound = false
+++

Four steps in design/usecases/frob.grmb:307-337 move a ticket, bound to `State` in crates/frob-pm/src/model.rs:97 (that enum holds two life cycles, so two entities cover it). The ledger stores `triage`, `todo`, `in-progress` and `done`; landed and reverted are read from git and are no states here. Start after F05 (~C27RA6M), which changes the enum. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D01). No story: a slice of the language design.

Why this text is new: FL15: only four states are stored. Decided in FL15 (docs/design/shared/open-points-2026-12/04-frob.md#fl15). The old text stands in the history of this ticket.
