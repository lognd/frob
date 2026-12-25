+++
id = "01M8MYEDSWEA0MMFZ5TAHSEB1X"
title = "grimble language surface hardening: audit 16 F6-F13 (host patterns, hidden text, suggested grants)"
type = "security"
category = "todo"
priority = "high"
points = 2
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-11-30T00:42:27Z"
updated = "2026-12-25T14:44:58Z"
labels = ["no-story"]

[[acceptance]]
text = "Each remaining finding of F6-F13 (~3AJ7CTA) has a failing fixture that now passes"
bound = false
+++

Drop the ceiling-level items; effects have no levels. Keep host patterns, hidden text and suggested grants.

Why this text is new: D58: no permission levels, as the ticket's own note says. Decided in D58, D05 (docs/design/shared/open-points-2026-12/03-language.md#d58; docs/design/grimble/review-2026-12/01-decisions.md#d05). The old text stands in the history of this ticket.
