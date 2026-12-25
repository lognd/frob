+++
id = "01M8MZAR4WPWDNWAH895T4DJ3Q"
title = "grimble: capabilities.md gives CAP006 and MDL020-022 other meanings than the binary (audit-16 F12)"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-11-30T00:57:56Z"
updated = "2026-12-25T14:42:46Z"
labels = ["no-story"]
+++

The ids keep the meanings of the binary (LANGUAGE.md section 8); the rows of capabilities.md are corrected. No story: internal hardening backlog from audit 16.

Why this text is new: `forbid` in a model is gone (D05, review ticket note), and named slots (host=, port=) and grimble "3" parse today. capabilities.md still gives CAP006 and MDL020 to MDL022 other meanings than the code. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
