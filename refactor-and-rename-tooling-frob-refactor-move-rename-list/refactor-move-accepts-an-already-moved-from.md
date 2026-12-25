+++
id = "01MAEZ6EYS83CQMMHT06H9G3DT"
title = "refactor move accepts an already-moved FROM"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTJ2NCAX650MRVG86D4QQ"
reporter = "lognd"
created = "2026-12-22T13:31:33Z"
updated = "2026-12-25T14:44:02Z"

[[acceptance]]
text = "After `git mv`, `frob refactor move A B` proposes the rekey and applying the plan writes it without E-MOVE-MISSING"
bound = false
+++

`refactor move` proposes and writes with `--apply-plan ID`.

Why this text is new: FL24: five commands propose; `--apply` is gone. Decided in FL24 (docs/design/shared/open-points-2026-12/04-frob.md#fl24). The old text stands in the history of this ticket.
