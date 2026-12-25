+++
id = "01M9X0E0W1ZY9TPNFEHD8XJEC0"
title = "caps: secret, process.signal and thread atoms; os.kill out of process.spawn"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-15T14:06:49Z"
updated = "2026-12-25T14:45:32Z"

[[acceptance]]
text = "Os.kill is process.signal, not process.spawn, and each atom has a fixture"
bound = false
+++

The `db.*` names exist already. Add what is missing of secret, process.signal and thread (process.signal overlaps ZKTSA48: do it once).

Why this text is new: D53: the four db names exist. Decided in D53 (docs/design/shared/open-points-2026-12/03-language.md#d53). The old text stands in the history of this ticket.
