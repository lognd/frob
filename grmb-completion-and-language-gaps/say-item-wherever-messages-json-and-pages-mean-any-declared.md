+++
id = "01MAN76Q831WS83T6ERGAEYPR2"
title = "Say `item` wherever messages, JSON and pages mean any declared thing"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-24T23:46:56Z"
updated = "2026-12-24T23:47:24Z"
idempotency_key = "review-2026-12-N04"
labels = ["no-story"]
scope = ["crates/grimble*/**", "crates/frob*/**", "crates/gob-check/**", "crates/gob-symbols/**", "crates/gob-directives/**", "crates/gob-testsupport/**", "docs/schemas/**", "docs/design/pages.toml", "docs/README.md", "changelog.d/**", "docs/design/grimble/**", "docs/reference/**"]

[[links]]
kind = "blocks"
target = "01MAN76QYX9ZTB80E24TTZWGSZ"

[[links]]
kind = "blocks"
target = "01MAN76WZVZRMN20HZW0AWK372"

[[acceptance]]
text = "No message and no JSON field says entity for a declared item (today 46 strings in 12 crates, tests not counted)"
bound = false

[[acceptance]]
text = "What reads the JSON (crates/gob-check/src/sibling_doc.rs, crates/frob-evidence/src/design.rs) changes in the same commit, and the changelog names the field"
bound = false

[[acceptance]]
text = "grmb-entities.md becomes grmb-items.md through `frob refactor move`, so every link follows"
bound = false
+++

Messages, JSON fields and about 510 places in the design pages call every declared thing an entity. N09 needs that word for a stored thing. Rename before anything new uses it. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D01). No story: a slice of the language design.
