+++
id = "01MAPTABDHV73H4205V3YWG79Y"
title = "A shipped rule names its source, or it does not load (PACK011)"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAGAR7A1NF1GRHTX78MNW08H"
reporter = "lognd"
created = "2026-12-25T14:40:13Z"
updated = "2026-12-25T14:40:57Z"
idempotency_key = "open-2026-12-R01"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/gob-packs/**", "crates/gob-plan/**", "crates/gob-dev/src/render/**", "docs/reference/rules/**", "docs/contributing/**"]

[[links]]
kind = "blocked-by"
target = "01MAPTA1EYSSZTPB35PJNJ6GVN"

[[links]]
kind = "blocked-by"
target = "01MAPTA4MWR4FGHJ2TD5D7YEEB"

[[acceptance]]
text = "A rule file of a pack, shipped or from outside, without that part is PACK011; a project's own rule never is. The rules written in Rust are R05 (~FYRX3XT)"
bound = false

[[acceptance]]
text = "The rule files that ship without a source today stand in a list that a test lets only get shorter"
bound = false

[[acceptance]]
text = "`explain ID` prints finds, why, way out, source and judged"
bound = false

[[acceptance]]
text = '`tier`, `since`, `severity`, `polarity`, `must_measure`, `scope`, `version` and "never Unresolved" are gone from all rule pages'
bound = false

[[acceptance]]
text = "`docs/contributing` tells an author: name the cheapest edit that makes the finding go away; if it makes the code worse, the rule asks the wrong question"
bound = false

[[acceptance]]
text = "`shown by` holds when that test passed in the last complete list; a pack brings it along in `shown/`, and only the repository the pack comes from runs it"
bound = false
+++

`explain` ends with `## Source`: an address with its section, the sentence the rule rests on and the day it was read; `shown by PATH`, a test that shows the damage; or `two files disagree`. The page of a rule is generated from the rule and holds only what somebody acts on.

Words: ## Source.

Rules: PACK011.

Decided in D64 (docs/design/shared/open-points-2026-12/03-language.md#d64). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key R01.

no-story: the story behind it is the decision page; this ticket builds one part of it.
