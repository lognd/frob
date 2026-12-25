+++
id = "01M7EXVA6CM1T5N8G1HWN033XT"
title = "`frob status --view stats`: where many changes and many findings meet, per file"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAGAR7A1NF1GRHTX78MNW08H"
reporter = "lognd"
created = "2026-11-15T06:20:53Z"
updated = "2026-12-25T14:48:16Z"
idempotency_key = "static-research-k13"
labels = ["no-story"]

[[acceptance]]
text = "Fixture order is stable"
bound = false
+++

Rank files by commits in a window times current findings, top N, deterministic.

Why this text is new: There is no `frob stats`; it is a view. Decided in FL23 (docs/design/shared/open-points-2026-12/04-frob.md#fl23). The old text stands in the history of this ticket.
