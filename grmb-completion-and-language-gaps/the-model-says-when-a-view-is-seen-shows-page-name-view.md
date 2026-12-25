+++
id = "01MAPTADYPH1MAM9WB8A2EVEBQ"
title = "The model says when a view is seen: `shows page NAME.VIEW`"
type = "story"
category = "todo"
priority = "medium"
points = 8
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-25T14:40:15Z"
updated = "2026-12-25T14:40:15Z"
idempotency_key = "open-2026-12-C17"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/grimble-model/**", "crates/grimble-bind/**", "crates/grimble-check/**", "crates/crunk-spec/**", "docs/design/grimble/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT9BY04YM6Q691W3F7RBQJ"

[[acceptance]]
text = "The example of CK1 parses, and `fmt` keeps it"
bound = false

[[acceptance]]
text = "A page, view or actor that is not there is MDL006 with the nearest name"
bound = false

[[acceptance]]
text = "PLAN075 asks for the four things of CK1 rule 4; a step without a number fails nothing and is a question in `next`"
bound = false

[[acceptance]]
text = "`shows page` counts as a way for PLAN008; a route whose page no step names is PLAN057"
bound = false

[[acceptance]]
text = "`design/flows/`, the sitemap and UX001 to UX012 go in the same change"
bound = false

[[acceptance]]
text = "A view with `sorry` that an outcome with a real test shows is DRAFT001, reported by grimble, because it reads both files"
bound = false

[[acceptance]]
text = "`data-step` in a drawing or in the code names a step that exists and happens on this page"
bound = false

[[acceptance]]
text = "`verified_by` may stand behind `end ok` and `end err`"
bound = false
+++

New clause after an `end` and after a step of ours; `on page` takes one or more views. Grimble reads the names of pages, views and actors through one small shared reader. Crunk never reads the model: for a reviewer's packet grimble writes the step, its outcomes and the views before and after.

Words: shows page.

Rules: PLAN075 PLAN008 PLAN057 MDL006 DRAFT001.

Decided in CK1 (docs/design/shared/open-points-2026-12/01-crunk.md#ck1). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key C17.

no-story: the story behind it is the decision page; this ticket builds one part of it.
