+++
id = "01MAPT8X186J38MREM770AFY9M"
title = "crunk: import the values a project already has"
type = "story"
category = "todo"
priority = "high"
points = 5
parent = "01MA2PT9FREMZ9KWERVWS4T09B"
reporter = "lognd"
created = "2026-12-25T14:39:25Z"
updated = "2026-12-25T14:39:25Z"
idempotency_key = "open-2026-12-C03"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/crunk-tokens/**", "crates/crunk/src/dtcg.rs", "crates/crunk/src/extract.rs"]

[[links]]
kind = "blocked-by"
target = "01MAPT8WDFPRT5T8MX04QSVN62"

[[acceptance]]
text = "After an import and an export every variable of the project has the value it had before, in each of its modes; a test compares the two in a browser"
bound = false

[[acceptance]]
text = 'A name that does not follow from its place is kept with `css = "--ink"`'
bound = false

[[acceptance]]
text = "What cannot be placed is listed with file and line and left alone"
bound = false

[[acceptance]]
text = "The command proposes no scale and changes no value"
bound = false
+++

`crunk import css FILE` and `crunk import dtcg FILE` write `design/tokens/*.toml` once. The value decides the kind, the first word of the name only between lengths. The CSS variables move into a file of their own, which is an export from then on.

Words: import css, import dtcg.

Decided in CK5 (docs/design/shared/open-points-2026-12/01-crunk.md#ck5). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key C03.

no-story: the story behind it is the decision page; this ticket builds one part of it.
