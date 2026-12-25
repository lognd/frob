+++
id = "01MAPTAC1XZD8EC9HXAV12GDGP"
title = "crunk: the project's own tests take the shots"
type = "story"
category = "todo"
priority = "medium"
points = 8
parent = "01MA2PT9FREMZ9KWERVWS4T09B"
reporter = "lognd"
created = "2026-12-25T14:40:13Z"
updated = "2026-12-25T14:40:13Z"
idempotency_key = "open-2026-12-C09"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/crunk/src/init/**", "crates/crunk-check/**", "crates/crunk-gallery/**", "docs/guides/crunk.md"]

[[links]]
kind = "blocked-by"
target = "01MAPT8XN4CAJAX1T5XYAM0YXR"

[[acceptance]]
text = "Two calls in a row on an unchanged page give the same bytes on one machine; animations, caret, fonts and pictures are waited for"
bound = false

[[acceptance]]
text = "`[crunk] mask` paints a box grey; one view in twenty is taken twice, and a difference names the box"
bound = false

[[acceptance]]
text = "Any program can write the format: a small JSON schema is published, and a test reads a shot written by hand"
bound = false

[[acceptance]]
text = "`setLanguage` runs the same tests for the other languages in the slow lane, with pictures for the longest and one right-to-left language"
bound = false

[[acceptance]]
text = "Shots lie in `.frob/crunk/shots/` or `.crunk/shots/` and are ignored by git; the full run keeps them as an artifact"
bound = false

[[acceptance]]
text = "EXPORT001 reports a changed helper file"
bound = false

[[acceptance]]
text = "A device with `html = false` has shots without HTML; HTML in such a shot, or none in one of another device, is SPEC001"
bound = false
+++

`crunk init` writes one helper file for TypeScript or Python with `snapshot(page, "NAME.VIEW")`; `crunk check --fix` adds one project of the test program for each device that the brief names. A shot is a PNG, the page's HTML and one JSON file `crunk.shot/1`, taken once per mode. Crunk never starts the program. `[app] start` and the tables for mock data, sessions and network go.

Words: snapshot, mask.

Rules: EXPORT001.

Decided in CK2 (docs/design/shared/open-points-2026-12/01-crunk.md#ck2). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key C09.

no-story: the story behind it is the decision page; this ticket builds one part of it.
