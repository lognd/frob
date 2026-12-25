+++
id = "01MAPTB2C2C61E3J30XFYRX3XT"
title = "Sources for the 374 rules that are written in Rust"
type = "task"
category = "todo"
priority = "medium"
points = 8
parent = "01MAGAR7A1NF1GRHTX78MNW08H"
reporter = "lognd"
created = "2026-12-25T14:40:36Z"
updated = "2026-12-25T14:40:36Z"
idempotency_key = "open-2026-12-R05"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/*/src/rules/**", "crates/gob-mdtest/**", "crates/gob-dev/**"]

[[links]]
kind = "blocked-by"
target = "01MAPTABDHV73H4205V3YWG79Y"

[[acceptance]]
text = "A test reads these pages: each has `## Source` in the form of D64, or its family stands in a list that can only get shorter; at the end the list is empty"
bound = false

[[acceptance]]
text = "For each rule that went or became a hint the ticket names the page and says in one sentence what it says"
bound = false

[[acceptance]]
text = "The families are done in the order of how often they fire in this repository, one commit each"
bound = false
+++

R01 (~3YWG79Y) asks rule files for their source. The other rules have a page each beside the code (`crates/*/src/rules/*.md`), and most name none. One family after the other; a rule whose source says the thing is fine in the usual case goes or becomes a hint.

Decided in D64 (docs/design/shared/open-points-2026-12/03-language.md#d64). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key R05.

no-story: the story behind it is the decision page; this ticket builds one part of it.
