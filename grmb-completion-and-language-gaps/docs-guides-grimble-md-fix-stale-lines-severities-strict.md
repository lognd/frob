+++
id = "01M7EXVJ2EZKNPCK1F2WY2V5CG"
title = "docs/guides/grimble.md: fix stale lines (severities, strict, gate, link, empty model)"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-11-15T06:21:01Z"
updated = "2026-12-25T14:48:22Z"
labels = ["no-story"]

[[acceptance]]
text = "Each line matches the program"
bound = false

[[acceptance]]
text = "Gen --check passes"
bound = false
+++

Remove `--fail-on`, severity levels, `strict` and gate wording instead of correcting them; fix the link and the empty-model line.

Why this text is new: No severities and no gates; `--fail-on error|warn|advisory` cannot be documented as is. Decided in D17, D58, FL23 (docs/design/grimble/review-2026-12/01-decisions.md#d17; docs/design/shared/open-points-2026-12/03-language.md#d58; docs/design/shared/open-points-2026-12/04-frob.md#fl23). The old text stands in the history of this ticket.
