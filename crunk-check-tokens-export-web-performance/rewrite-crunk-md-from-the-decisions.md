+++
id = "01MAPT8Q0F0N5J420T6EETW9ET"
title = "Rewrite crunk.md from the decisions"
type = "docs"
category = "todo"
priority = "high"
points = 5
parent = "01MA2PT9FREMZ9KWERVWS4T09B"
reporter = "lognd"
created = "2026-12-25T14:39:19Z"
updated = "2026-12-25T14:40:43Z"
idempotency_key = "open-2026-12-C26"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["docs/design/crunk/**", "docs/design/shared/config-consolidation.md"]

[[links]]
kind = "blocked-by"
target = "01MAPT8PBAGJBZ1NB17R2Z5V4R"

[[acceptance]]
text = "`crunk.md` and `config-consolidation.md` 4.6 name no file kind, key or command that the decisions removed"
bound = false

[[acceptance]]
text = "The sections on crunk in verb-cohesion.md and independent-approval.md are left to F36 (~CSP8WNH), which has these two pages"
bound = false

[[acceptance]]
text = "The page is shorter than today and points to the decisions for reasons"
bound = false

[[acceptance]]
text = "The reasons that the pages give for what goes are moved to the decision, or dropped where the decision has them"
bound = false
+++

Sections 2, 4, 4.1, 5, 6, 8 and 9 of `docs/design/crunk/crunk.md` still describe screens, phases, profiles and rows in `crunk.lock`. The table "What this changes in decisions that exist" names each place. Paper only, so it comes first.

Decided in CK1 to CK16 (docs/design/shared/open-points-2026-12/01-crunk.md#ck1 to #ck16). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key C26.

no-story: the story behind it is the decision page; this ticket builds one part of it.
