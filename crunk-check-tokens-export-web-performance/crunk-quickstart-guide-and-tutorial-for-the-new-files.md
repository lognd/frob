+++
id = "01MAPTB6973ERCNJHAX0HNEAVT"
title = "crunk: quickstart, guide and tutorial for the new files"
type = "docs"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2PT9FREMZ9KWERVWS4T09B"
reporter = "lognd"
created = "2026-12-25T14:40:40Z"
updated = "2026-12-25T14:40:40Z"
idempotency_key = "open-2026-12-C27"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["docs/guides/crunk.md", "docs/tutorial/crunk/**"]

[[links]]
kind = "blocked-by"
target = "01MAPTAEK6ZRJZE27S0AC37SN4"

[[links]]
kind = "blocked-by"
target = "01MAPTAG079W13BVBG0FJTQMBH"

[[links]]
kind = "blocked-by"
target = "01MAPTAGTAC5HNNXJM25JJ0HS9"

[[links]]
kind = "blocked-by"
target = "01MAPTB5J1V0VJTTPERCPFSV1Y"

[[acceptance]]
text = "The quickstart leads from an empty folder to one drawn view with a green check, and its files and outputs are a fixture"
bound = false

[[acceptance]]
text = "`crunk tutorial` has parts for the first page, rules, tokens, texts, and a look of your own (`[feel]`, `signature`, `[never]`); every example runs in a test"
bound = false

[[acceptance]]
text = "The guide lists each design file with `crunk schema`, and says what a drawing cannot show and what only the running page can"
bound = false

[[acceptance]]
text = "It says that `check --fix` repairs only what a finding offers, and never promises that a command makes spacing right by itself"
bound = false

[[acceptance]]
text = "It says how tokens go to and come from other design tools in the DTCG format, and that agents reach the reading commands through `crunk serve`"
bound = false
+++

The guide and the tutorial still speak of screens, scenes and phases. They are written once, when the files and commands are there: brief, tokens, page files, drawings, pictures, reviews.

Decided in CK1, CK6, CK15 (docs/design/shared/open-points-2026-12/01-crunk.md#ck1, #ck6, #ck15). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key C27.

no-story: the story behind it is the decision page; this ticket builds one part of it.
