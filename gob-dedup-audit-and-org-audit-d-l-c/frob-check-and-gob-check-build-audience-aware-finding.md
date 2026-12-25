+++
id = "01M66JFKH9C5P32RFS1WPV35JV"
title = "frob-check and gob-check build audience-aware finding records"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MA2PTBG4GWBS2AMWM0FKXJZT"
reporter = "lognd"
created = "2026-10-30T14:12:38Z"
updated = "2026-12-25T14:48:17Z"
labels = ["no-story", "good-first"]
scope = ["crates/frob-check/**, crates/gob-check/**"]

[[acceptance]]
text = "A check run with a detected audience builds records through from_finding_for"
bound = false
+++

Both engines use FindingRecord::from_finding_for. No nature is stamped.

Why this text is new: hint replaces severity, nature and waivable_by. Decided in D54, FL24 (docs/design/shared/open-points-2026-12/03-language.md#d54; docs/design/shared/open-points-2026-12/04-frob.md#fl24). The old text stands in the history of this ticket.
