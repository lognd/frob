+++
id = "01M9P03W9JNQ2CA1W3YNAJB2Q5"
title = "Cells of a notebook and `.pyw` files are read as Python"
type = "bug"
category = "todo"
priority = "high"
points = 3
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T20:46:36Z"
updated = "2026-12-25T14:46:57Z"
labels = ["grimble", "redteam"]

[[acceptance]]
text = "A notebook and a `.pyw` file under a node without permissions that call `os.system` are CAP001, at the cell and its line (`report.ipynb::3:2`)"
bound = false

[[acceptance]]
text = "A line that starts with `!` counts as starting that program; one that starts with `%` is left out, and `%%bash` makes its cell a shell script"
bound = false

[[acceptance]]
text = "A notebook that is no valid JSON is `parse-error`; outputs of cells are never read"
bound = false
+++

Today they pass unseen (exit 0, `check: ok`). From L25 (~EF314ME) on a language that nothing reads stops with the cause `no-detector`, so nothing passes unseen any more. This ticket makes notebooks and `.pyw` files readable. `.svelte` and `.vue` stay `no-detector` until somebody needs them.

Why this text is new: D65 stops at a language that nothing reads; this makes two of the four readable. Decided in D65 (docs/design/shared/open-points-2026-12/03-language.md#d65). The old text stands in the history of this ticket.
