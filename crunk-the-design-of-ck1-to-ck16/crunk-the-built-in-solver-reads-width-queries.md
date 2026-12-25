+++
id = "01MAPT9CHVXV1BEQH4P853Y3EQ"
title = "crunk: the built-in solver reads width queries"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PT9FREMZ9KWERVWS4T09B"
reporter = "lognd"
created = "2026-12-25T14:39:41Z"
updated = "2026-12-25T14:39:41Z"
idempotency_key = "open-2026-12-C08"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/crunk-layout/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT9BY04YM6Q691W3F7RBQJ"

[[acceptance]]
text = "The test that compares the solver with a browser has at least five drawings with a width query and stays green"
bound = false

[[acceptance]]
text = "A drawing the solver cannot place is reported as such and is never clean"
bound = false

[[acceptance]]
text = "No layout result is stored in the repository"
bound = false
+++

The solver learns `@media (min-width: N)` and `(max-width: N)` as CK5 rule 7 allows them. Saved layout results in git go.

Decided in CK5, CK16 (docs/design/shared/open-points-2026-12/01-crunk.md#ck5, #ck16). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key C08.

no-story: the story behind it is the decision page; this ticket builds one part of it.
