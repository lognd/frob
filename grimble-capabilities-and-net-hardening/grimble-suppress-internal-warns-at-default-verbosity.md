+++
id = "01M7EXVKWWGF5CJJ9QFXN14A1R"
title = "grimble: suppress internal WARNs at default verbosity"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-11-15T06:21:03Z"
updated = "2026-12-25T14:48:26Z"
labels = ["no-story"]

[[acceptance]]
text = "Default run prints no internal tracing WARN"
bound = false
+++

Audit: the notes `frob-audit2-grimble` L8. gob_check::required DEAD001, gob_check::repo SYS015 and CODEOWNERS x3 WARNs leak at default verbosity.

Why this text is new: FL24 and F22 (~VMJ8Y1K) criterion 6 say `-q` prints the `result:` and `next:` lines, also into a pipe. So `init -q prints nothing` contradicts it, and F22 (~VMJ8Y1K) carries the JSON envelope. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
