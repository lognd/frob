+++
id = "01MAPTADB0TSGFGNC810CPH1WX"
title = "`crunk show`: pictures and a table of facts for a page, a view or a part"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PT9FREMZ9KWERVWS4T09B"
reporter = "lognd"
created = "2026-12-25T14:40:14Z"
updated = "2026-12-25T14:40:14Z"
idempotency_key = "open-2026-12-C16"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/crunk/**", "crates/crunk-gallery/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT9BY04YM6Q691W3F7RBQJ"

[[links]]
kind = "blocked-by"
target = "01MAPTAC1XZD8EC9HXAV12GDGP"

[[acceptance]]
text = "The output for `basket.declined` of the example is the printed one, line by line"
bound = false

[[acceptance]]
text = "It works without a browser and says that the pictures were drawn by the solver"
bound = false

[[acceptance]]
text = "A view that runs and gets a new look is shown twice, side by side"
bound = false

[[acceptance]]
text = "`--json` holds the same facts"
bound = false

[[acceptance]]
text = "`crunk show button` names the commit whose code the picture shows"
bound = false
+++

From the drawing while there is one, from the last shots afterwards. The table is the one printed on the page: role, text, worst contrast, height.

Words: show.

Takes away: `crunk design show`, `crunk gallery render`.

Decided in CK15 (docs/design/shared/open-points-2026-12/01-crunk.md#ck15). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key C16.

no-story: the story behind it is the decision page; this ticket builds one part of it.
