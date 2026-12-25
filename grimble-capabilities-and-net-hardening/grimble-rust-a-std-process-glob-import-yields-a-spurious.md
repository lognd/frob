+++
id = "01M9P03VJX0XKQMR6BP2DF1J4Z"
title = "grimble: Rust: a std::process glob import yields a spurious exit unresolved (the qualified-path call is B7DEW9J)"
type = "bug"
category = "todo"
priority = "low"
points = 2
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T20:46:35Z"
updated = "2026-12-25T14:42:00Z"
labels = ["grimble", "redteam"]

[[acceptance]]
text = "use std::process::*; does not produce an exit unresolved on std::process itself"
bound = false
+++

Measured s26 in the shadowing scratch repo.

Why this text is new: The open ticket B7DEW9J carries the qualified-path call `<Command>::new(..).status()`. Only the glob-import half is this ticket's own. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
