+++
id = "01MAN76TSE447GV9K2G3DA91F7"
title = "A list may stand wherever one name can stand"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-24T23:47:00Z"
updated = "2026-12-25T14:42:13Z"
idempotency_key = "review-2026-12-N06"
labels = ["no-story"]
scope = ["crates/grimble-model/**", "crates/grimble-bind/**", "docs/design/grimble/**"]

[[links]]
kind = "blocks"
target = "01MA2YT4F28SV3BR6Z3224BNT8"

[[links]]
kind = "blocks"
target = "01MAN76WZVZRMN20HZW0AWK372"

[[links]]
kind = "blocks"
target = "01MAN771V3BTH48CHRD69NG6SN"

[[links]]
kind = "blocks"
target = "01MAN77380MTGH2H1MR5ECTCH9"

[[acceptance]]
text = "Each place above accepts a list; one fixture per place"
bound = false

[[acceptance]]
text = "A name twice in one list is an error"
bound = false

[[acceptance]]
text = "`fmt` keeps the order of a list"
bound = false

[[acceptance]]
text = "`sends Pii, Secret;` on a flow without a contract needs clearance for the higher label and counts as `Pii` for erasure (FLOW013)"
bound = false
+++

One rule to teach: a list reads as if the line were written once for each name. `A only after B.o, C.p` needs both. One exception: behind `only after` and `leads to`, several outcomes of the SAME step mean one of them, because a step has only one outcome (small point 20 of the page on the language). Only a list of what is allowed is different (`only support, admin`, `calls only "f", "g"`, `via a, b`): there the list is the whole set. Places in this ticket, all of them forms that exist today: satisfies, labels and contracts of a flow, verified_by, outcomes in an arm, boundary flows and via. Order claims, `only`, moves and `never` bring their own lists with their own tickets. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D23, D31). No story: a slice of the language design.

Why this text is new: One exception to the rule on lists was found. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
