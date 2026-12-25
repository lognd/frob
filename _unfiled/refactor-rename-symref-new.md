+++
id = "01MAJWJGXCN5EK8F00SPNPKR4S"
title = "refactor rename SYMREF NEW"
type = "task"
category = "todo"
priority = "medium"
points = 5
reporter = "lognd"
created = "2026-12-24T02:02:40Z"
updated = "2026-12-25T14:47:12Z"
labels = ["standalone"]

[[acceptance]]
text = "A fixture rename applied from its plan leaves check with no new finding"
bound = false

[[acceptance]]
text = "A changed tree gives E-PLAN-STALE"
bound = false
+++

Plans by default; writes with --apply-plan ID (E-PLAN-STALE, E-PLAN-DIRTY, never commits). Rewrites frob:tests, frob:doc, accept sites and baseline places. No lock rows.

Why this text is new: --apply becomes --apply-plan; no lock rows; the baseline is PLACE = N. Decided in FL23, FL21, FL22 (docs/design/shared/open-points-2026-12/04-frob.md#fl23, #fl21, #fl22). The old text stands in the history of this ticket.
