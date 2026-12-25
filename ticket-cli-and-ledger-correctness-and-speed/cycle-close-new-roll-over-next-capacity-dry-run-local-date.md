+++
id = "01MA2NMJC2X1Z1AW82RJVTQCZ4"
title = "cycle close/new roll-over: --next-capacity, --dry-run, local-date cycle dates"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAGAR2V3A5G3QWXKEM4AGEYB"
reporter = "lognd"
created = "2026-12-17T18:53:36Z"
updated = "2026-12-25T14:46:34Z"
+++

Lithos roll-over friction: cycle close cannot set next capacity ; no --dry-run or undo for close/new; cycle dates follow UTC so a local evening is recorded as the next day. Source: 20261215T093613Z (cycle roll-over section).

Why this text is new: There is no `cycle edit`, and `cycle close --next-goal` already creates the next cycle without an overlap refusal (c78bbf4c506, plan_next in lifecycle.rs). The other points are open. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
