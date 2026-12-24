+++
id = "01MAN774K397H1NBRKGCMXMFCY"
title = "Editing a rule needs a review when findings would stop"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAFWTG0Z0TQGK3SN8VW9HXGT"
reporter = "lognd"
created = "2026-12-24T23:47:10Z"
updated = "2026-12-24T23:47:34Z"
idempotency_key = "review-2026-12-N20"
labels = ["no-story"]
scope = ["crates/frob-check/**", "crates/gob-plan/**", "crates/gob-review/**", "crates/gob-lock/**", "docs/design/grimble/**"]

[[links]]
kind = "blocks"
target = "01MAN773XX6ZXKM3DGJYT6XYAK"

[[acceptance]]
text = "The approval shows the rule before and after the edit, and each finding that would stop"
bound = false

[[acceptance]]
text = "An edit that only adds findings needs no approval"
bound = false
+++

The approval table (independent-approval.md:93-105) has no class for rule text. One changed line can silence a rule. New class `rule`, tier `review`: the text of a rule, a knob or a table. Libraries come with N19. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D15, D17). No story: a slice of the language design.
