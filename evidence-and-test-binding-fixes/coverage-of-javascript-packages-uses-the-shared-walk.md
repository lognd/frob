+++
id = "01M9GT8WP8WABB5GEB0T4E3DC6"
title = "Coverage of JavaScript packages uses the shared walk"
type = "bug"
category = "todo"
priority = "medium"
points = 5
parent = "01MAGAR3ZBT5YTTR9D02X288FF"
reporter = "lognd"
created = "2026-12-10T20:28:16Z"
updated = "2026-12-25T14:47:48Z"

[[acceptance]]
text = "`child_dirs` in coverage/js.rs (packages of a JS workspace) goes through gob-walk or the shared workspace expander, and no coverage provider's skip list repeats .git, .frob, node_modules or target"
bound = false
+++

Left: `child_dirs` in coverage/js.rs.

Why this text is new: Five of six places are done. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
