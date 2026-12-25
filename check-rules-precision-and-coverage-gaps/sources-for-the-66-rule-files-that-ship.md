+++
id = "01MAPTATAC0SAZTCC1XP8DVYRX"
title = "Sources for the 66 rule files that ship"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAGAR7A1NF1GRHTX78MNW08H"
reporter = "lognd"
created = "2026-12-25T14:40:28Z"
updated = "2026-12-25T14:40:28Z"
idempotency_key = "open-2026-12-R02"
labels = ["no-story", "design:open-points-2026-12", "creates:crates/gob-packs/shipped/**"]
scope = ["crates/gob-packs/shipped/**"]

[[links]]
kind = "blocked-by"
target = "01MAPTABDHV73H4205V3YWG79Y"

[[links]]
kind = "blocked-by"
target = "01MAPTAQ2NJCK4VG137YC4DKB4"

[[acceptance]]
text = "Every shipped rule file has its `## Source`, and the list of R01 (~3YWG79Y) is empty"
bound = false

[[acceptance]]
text = "For each rule that went or became a hint the ticket names the page and says in one sentence what it says"
bound = false

[[acceptance]]
text = "A rule that only a program can prove has a test in `shown/` of its pack, which the full run starts"
bound = false
+++

Open the page behind each rule, read it, and write address, section, sentence and day into the rule. A rule whose page calls the thing fine in the usual case goes; one whose page names exceptions becomes a hint.

Decided in D64 (docs/design/shared/open-points-2026-12/03-language.md#d64). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key R02.

no-story: the story behind it is the decision page; this ticket builds one part of it.
