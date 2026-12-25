+++
id = "01MA2PV5WKHFWG8GJ2A0EM6VP1"
title = "language-v2 L8: proof joins (satisfies from flow, claim, boundary)"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MA2PT6WWD7NS2KGW2ARP70E1"
reporter = "lognd"
created = "2026-12-17T19:14:41Z"
updated = "2026-12-25T14:41:40Z"
idempotency_key = "e0-slice-L8"

[[links]]
kind = "blocked-by"
target = "01MA2PV3SK8MQZ4YKG9N9YHNBZ"

[[acceptance]]
text = "R_herm_1 reads the claim's verdict, and an Unresolved claim gives VMOD004"
bound = false
+++

Keep satisfies and VMOD004. The states are bound and verified as FL28 defines them, not owed, cited, passing.

Why this text is new: FL28 fixes what verified and bound mean; passing has no run source. Decided in FL28, D10 (docs/design/shared/open-points-2026-12/04-frob.md#fl28; docs/design/grimble/review-2026-12/01-decisions.md#d10). The old text stands in the history of this ticket.
