+++
id = "01MB94STEKHW92XV9WKRNA6DT2"
title = "work-truth W5b: gen:plan blocks in design pages verified by gen --check"
type = "task"
category = "todo"
priority = "medium"
points = 3
reporter = "lognd"
created = "2027-01-01T17:29:45Z"
updated = "2027-01-01T17:29:45Z"
labels = ["no-story", "standalone"]

[[acceptance]]
text = "A page block <!-- gen:plan NAME --> equals the docs plan table; gen --check flags drift"
bound = false
+++

## Start here
crates/gob-dev/src/render/plan_blocks.rs, crates/grimble/src/docs_plan.rs (plan_table), docs/design/grimble/work-truth.md section 2.3.

Given a design page with a gen:plan NAME marker pair
When cargo dev gen plan-blocks runs (or gen all)
Then the block body is the table of grimble docs plan NAME, and gen --check reports a differing page as GEN001 drift

Standalone: work-truth W5b remainder follow-up, no parent story
