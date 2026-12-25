+++
id = "01MANDDWKY53959PRYZYHZ568C"
title = "What code does in a browser needs a permission: `storage`, `page.listen`, `frame.allow`"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-25T01:35:42Z"
updated = "2026-12-25T01:39:58Z"
idempotency_key = "review-2026-12-N46"
labels = ["no-story"]
scope = ["packs/core-effects/**", "crates/grimble-capabilities/**", "crates/grimble-bind/**", "docs/design/grimble/**"]

[[links]]
kind = "blocks"
target = "01M1WJMD4X9V1J73F33REPG8H8"

[[acceptance]]
text = "The four lines of the TypeScript snippet in D46 are a fixture: three findings, one nothing"
bound = false

[[acceptance]]
text = "A computed key, event or feature is Unresolved"
bound = false

[[acceptance]]
text = '`claim shut { never web uses frame.allow; }` fails on an iframe with `allow="camera"`'
bound = false

[[acceptance]]
text = "The web projects in the corpus are measured first; the ticket says how many lines a real front end needs"
bound = false

[[acceptance]]
text = "The word list, the one-page sheet and the formatter know the new words"
bound = false
+++

`storage.write(area, key)`, `storage.read(area, key)`, `page.listen(event)`, `frame.allow(feature)` in the core list, not in a pack. HTML that is put in as raw text is `code.eval`. The row for `localStorage`, which only COH002 uses today (packs/core-effects/atoms.toml:602), becomes part of `storage.write`. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D46). No story: a slice of the language design.
