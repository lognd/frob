+++
id = "01M8M95ETYV39C1YASBQ3SX8NH"
title = "grimble: duplicate names inside a system not MDL001; on_fault policy bad unit not MDL009; CRLF columns wrong"
type = "bug"
category = "todo"
priority = "medium"
points = 5
parent = "01MAGAQZFNWGHSB59THDR503PW"
reporter = "lognd"
created = "2026-11-29T18:30:34Z"
updated = "2026-12-25T14:47:16Z"
labels = ["no-story"]
+++

see audit 3. (no parent story: found by the 2026-11 release audit; see audit reports.)

Why this text is new: `ambient` was renamed to `on_fault` before version 1 (crates/grimble-model/src/keywords.rs renamed words). Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
