+++
id = "01MAPTAXMJPD6PJDGNDQ1356VD"
title = "crunk: the look of a part is read from the running code"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PT9FREMZ9KWERVWS4T09B"
reporter = "lognd"
created = "2026-12-25T14:40:31Z"
updated = "2026-12-25T14:40:31Z"
idempotency_key = "open-2026-12-C13"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/crunk-check/**", "crates/crunk/src/init/**"]

[[links]]
kind = "blocked-by"
target = "01MAPTA0V0W7QSKGP3PDC6EE48"

[[links]]
kind = "blocked-by"
target = "01MAPTAWTJK22AV4FEWVAJA1F5"

[[acceptance]]
text = "A captured part, drawn again, differs from the running one by at most 1 px in every box; three parts of different kind are the fixture"
bound = false

[[acceptance]]
text = "The width range of a built part comes from the test; a drawing that puts it into a narrower place is COMP002 with both numbers"
bound = false

[[acceptance]]
text = "A captured part is compared with the one of the base as a view is (LOOK002), and a changed look stands in the reviewer's packet as before and after"
bound = false

[[acceptance]]
text = "Without a run that captured it, a drawing says which part is missing and draws the rest; `frob test fetch` brings the captured parts of the last tested commit"
bound = false

[[acceptance]]
text = "The helper puts the part into the look that a form names: hover, focus, pressed"
bound = false

[[acceptance]]
text = "It is taken on the first device of the brief unless the test names another"
bound = false
+++

`snapshot(page, "button", { variant: "primary", width: [120, 560] })` writes the part as it runs, as one HTML file beside the shots (`.frob/crunk/shots/parts/`), never into git. A property stands there with its value; where exactly one token has this value, with the name of the token. A drawing that uses `<Button>` takes the captured part when the form is built, otherwise the drawn one.

Words: data-code, data-digest.

Decided in CK4 (docs/design/shared/open-points-2026-12/01-crunk.md#ck4). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key C13.

no-story: the story behind it is the decision page; this ticket builds one part of it.
