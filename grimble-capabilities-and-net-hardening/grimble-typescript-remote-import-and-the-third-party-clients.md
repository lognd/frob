+++
id = "01M9P03PGCYY099GZ1Y6M0R44J"
title = "grimble: TypeScript remote import and the third-party clients execa, shelljs, open and ky give no finding"
type = "bug"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T20:46:30Z"
updated = "2026-12-25T14:44:03Z"
labels = ["grimble", "redteam"]

[[acceptance]]
text = "import 'https://..' and import('https://..') report net.connect or code.eval"
bound = false

[[acceptance]]
text = "execa, shelljs, open and ky have vocabulary entries or are Unresolved"
bound = false
+++

Measured 12h: t13, t24, t25, t27, u11-13, u36, u41, u42, u44, u50-52.

Why this text is new: (0,eval) and string timers are built (701f4de8aa7), and Deno, Bun.spawn, Worker, pg and better-sqlite3 have rows or detectors. `unknown-callee` was renamed (b518f0efa21). Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
