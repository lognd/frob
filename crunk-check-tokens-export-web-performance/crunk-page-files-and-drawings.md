+++
id = "01MAPT9BY04YM6Q691W3F7RBQJ"
title = "crunk: page files and drawings"
type = "story"
category = "todo"
priority = "medium"
points = 8
parent = "01MA2PT9FREMZ9KWERVWS4T09B"
reporter = "lognd"
created = "2026-12-25T14:39:40Z"
updated = "2026-12-25T14:39:40Z"
idempotency_key = "open-2026-12-C07"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/crunk-spec/**", "crates/crunk-scene/**", "crates/crunk-check/**", "crates/crunk-rules/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT8YABVDQ2BNWC8J9EP0HC"

[[links]]
kind = "blocked-by"
target = "01MAPT9BAHMXPTZGHV4B70KN13"

[[acceptance]]
text = "Every attribute in the table of CK2 rule 2 works; another `data-` attribute is left alone, an unknown one of ours is SPEC001"
bound = false

[[acceptance]]
text = "A view with no drawing and no test is VIEW001; one with both, or with two tests, is VIEW002, and `check --fix` takes it out of the drawing"
bound = false

[[acceptance]]
text = "`data-new-look-of` keeps a view that runs already out of VIEW002 until it is built"
bound = false

[[acceptance]]
text = '`layout.html` is put around every page; `data-layout="none"` leaves it out'
bound = false

[[acceptance]]
text = "One `<style>` block with nothing but width queries on named boxes loads, any other script or style is SCENE001"
bound = false

[[acceptance]]
text = "The example of the page (basket, two parts, brief, tokens) is a fixture and gives the printed output"
bound = false

[[acceptance]]
text = "`crunk schema` prints a JSON schema for the brief, a page file and a token file, and the fixtures fit it"
bound = false

[[acceptance]]
text = "A key in a drawing that no message file has is CONTENT003, and so is a place that the drawing does not fill"
bound = false

[[acceptance]]
text = "A page file has the keys of the table in CK1 and needs none of them; another key is SPEC001 with the nearest one. For a view that is neither drawn nor built only VIEW001 is reported"
bound = false

[[acceptance]]
text = "A page in a folder below `design/pages/` carries the folder in front of its name (`admin/orders.empty`), and a folder of drawings may have a `layout.html` of its own"
bound = false
+++

The sections of `design/pages/NAME.toml` are the views of a page; `design/drawings/NAME.html` shows them until they are built. `design/scenes/`, screen, flow, state and prototype files go in the same change.

Words: data-view, data-new-look-of, data-copy, data-with-NAME, data-repeat.

Rules: VIEW001 VIEW002 SCENE001 SCENE002 SPEC001.

Decided in CK1, CK2, CK5 (docs/design/shared/open-points-2026-12/01-crunk.md#ck1, #ck2, #ck5). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key C07.

no-story: the story behind it is the decision page; this ticket builds one part of it.
