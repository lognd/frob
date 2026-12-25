+++
id = "01M48PC2EHP611CJ8H2MJG5PAQ"
title = "gob-mdtest: unknown directives and attribute keys are parse errors"
type = "task"
category = "todo"
priority = "low"
points = 5
parent = "01M47QTS14TAZQ67NN2M9NHDJP"
reporter = "lognd"
created = "2026-10-06T13:27:42Z"
updated = "2026-12-25T14:46:48Z"
labels = ["no-story"]
scope = ["crates/gob-mdtest/**", "crates/*/tests/mdtest/**"]

[[acceptance]]
text = "parse tests for each case"
bound = false

[[acceptance]]
text = "all corpora pass or are fixed"
bound = false

[[acceptance]]
text = "An expect value outside fire, clean, cannot_tell, notapplicable is a parse error listing the allowed set"
bound = false
+++

Any HTML comment directive other than a known one (plus a small formatter allowlist) and any unknown info-string key are parse errors, and a fence with rule= but no expect= is an error instead of silent documentation (ty parser). Source: notes/research/rule-testing.md (D103).

no-story: internal engineering task in gob-mdtest; it has no direct user-visible outcome of its own, which is carried by its parent/epic or by the release notes.

Why this text is new: The word for a place that a rule cannot judge is `cannot_tell` (D65). Decided in D65 (docs/design/shared/open-points-2026-12/03-language.md#d65). The old text stands in the history of this ticket.
