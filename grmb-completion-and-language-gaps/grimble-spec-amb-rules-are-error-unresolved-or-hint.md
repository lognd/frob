+++
id = "01M6D2TV9TYGNJD65M0SF024AX"
title = "grimble spec: AMB rules are Error, Unresolved or hint"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-11-02T02:53:50Z"
updated = "2026-12-25T14:47:40Z"
scope = ["docs/design/grimble/grmb-spec.md"]

[[acceptance]]
text = "No severity level stands for any AMB rule"
bound = false

[[acceptance]]
text = "Guesses are listed as hints"
bound = false
+++

`entity` and `idempotent per KEY` answer the syntax question. Remove the AMB severity table from grmb-spec.md.

Why this text is new: D17: there are only Error and Unresolved, so no severity table is reconciled. Decided in D01, D02, D17, D54 (docs/design/grimble/review-2026-12/01-decisions.md#d01, #d02, #d17; docs/design/shared/open-points-2026-12/03-language.md#d54). The old text stands in the history of this ticket.
