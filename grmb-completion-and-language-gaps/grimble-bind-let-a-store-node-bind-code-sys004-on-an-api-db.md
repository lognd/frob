+++
id = "01M7EXW63RFTEY227CN0DAXBQ8"
title = "grimble-bind: let a store node bind code (SYS004 on an api -> db flow)"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-11-15T06:21:22Z"
updated = "2026-12-25T14:41:40Z"
labels = ["no-story"]

[[acceptance]]
text = "An api -> db flow with a store node raises no SYS004"
bound = false

[[acceptance]]
text = "A store node that owns `migrations/**` raises no SYS004"
bound = false
+++

Audit: ~/projects/frob-audit2-grimble.md friction log. A store node cannot bind code so an api -> db flow gives SYS004. Decided (D01): a store owns its schema and its migrations (`owns "migrations/**"`), and SYS004 is not raised for it. It is not a writer of its entities.

Why this text is new: The body says "Decide and implement". It is decided: a store owns its schema and its migrations, and SYS004 is not raised for it (02-tickets.md R76, D01). Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
