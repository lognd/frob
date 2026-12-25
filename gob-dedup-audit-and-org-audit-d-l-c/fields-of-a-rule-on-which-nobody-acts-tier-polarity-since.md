+++
id = "01M625YHJ4D4JXFFRAXMA4YZGM"
title = "Fields of a rule on which nobody acts: `tier`, `polarity`, `since`"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M61MHM8ER57BA9VVKXDTE2G7"
reporter = "lognd"
created = "2026-10-28T21:16:38Z"
updated = "2026-12-25T14:49:05Z"
idempotency_key = "org-R8"
labels = ["no-story"]
scope = ["crates/gob-rules/**"]

[[links]]
kind = "blocked-by"
target = "01MAPTA7GDV9GJSSM6GEF314ME"

[[links]]
kind = "blocked-by"
target = "01MAPTABDHV73H4205V3YWG79Y"

[[acceptance]]
text = "The attributes are gone from `#[rule]` and from the JSON"
bound = false

[[acceptance]]
text = "Nothing but the number of the form changes for a reader"
bound = false
+++

What is left of this plan. Unresolved is a result of its own already, `must_measure` goes with L25 (~EF314ME), a life cycle of rules is not built (a rule is there or gone), and the pages change with R01 (~3YWG79Y).

Why this text is new: D65 takes `must_measure`; the rest stands. Decided in D64,D65 (docs/design/shared/open-points-2026-12/03-language.md#d64, #d65). The old text stands in the history of this ticket.
