+++
id = "01M9PV62X05QSQ70NGYBPGSTTY"
title = "Minor grimble CLI message gaps: ack, fmt, scenario show, config, CAP005 warn"
type = "bug"
category = "todo"
priority = "medium"
points = 2
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-13T04:39:40Z"
updated = "2026-12-25T14:45:11Z"

[[acceptance]]
text = "One test per remaining message, unknown names suggest existing ones"
bound = false
+++

Drop the plan-flag item; use today's command names.

Why this text is new: `--from-design` goes and grimble has `scenario show` and `config show`. Decided in FL23, FL26 (docs/design/shared/open-points-2026-12/04-frob.md#fl23, #fl26). The old text stands in the history of this ticket.
