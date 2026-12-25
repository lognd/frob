+++
id = "01MA6MM0RF1G8C339CBD6Q1A36"
title = "The help of a command that proposes names the next step with `--apply-plan ID`"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MA2PT7PQM98J6R0K2MVTJABQ"
reporter = "lognd"
created = "2026-12-19T07:52:47Z"
updated = "2026-12-25T14:41:08Z"
labels = ["standalone"]

[[acceptance]]
text = "the four self-loop lines are gone from crates/gob-cli/walk-allowlist.txt and the breadcrumb walk tests pass"
bound = false
+++

The DS8 breadcrumb walk finds verbs whose help Next: is the same verb with an apply flag, so the trail never reaches `next`: crunk outline (outline --node <id>), frob cycle plan (--apply), frob ticket doctor (--fix), grimble shrink (--apply). Decide how a verb names the step after its apply form (a second crumb, or Next: the verb that follows the apply), fix the four, then delete their lines in crates/gob-cli/walk-allowlist.txt.

Standalone: Discoverability follow-up to DS8 (docs/design/shared/discoverability.md section 5); the slices are standalone
