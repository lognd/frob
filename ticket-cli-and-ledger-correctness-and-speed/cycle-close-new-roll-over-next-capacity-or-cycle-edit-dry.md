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
updated = "2026-12-25T14:41:08Z"
+++

Lithos roll-over friction: cycle close cannot set next capacity (needs cycle edit); no --dry-run or undo for close/new; cycle dates follow UTC so a local evening is recorded as the next day; cycle new refuses dates overlapping the still-open cycle during a close-then-new sequence. Source: 20261215T093613Z (cycle roll-over section).
