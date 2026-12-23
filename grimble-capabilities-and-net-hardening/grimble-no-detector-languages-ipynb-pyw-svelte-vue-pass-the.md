+++
id = "01M9P03W9JNQ2CA1W3YNAJB2Q5"
title = "grimble: no-detector languages (.ipynb, .pyw, .svelte, .vue) pass the gate with a non-required unresolved"
type = "bug"
category = "todo"
priority = "high"
points = 3
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T20:46:36Z"
updated = "2026-12-23T07:15:18Z"
labels = ["grimble", "redteam"]

[[acceptance]]
text = "A notebook or .pyw owned by a no-grant node containing os.system fails the gate or at least gets a required unresolved"
bound = false

[[acceptance]]
text = "Notebook code cells are scanned as Python"
bound = false
+++

Related to 12f note on fail_on_unresolved; the pass-through is confirmed for ipynb, .pyw, .svelte and .vue (exit 0, check: ok). The non-UTF-8 Python case (12f ~3WZFXM4) was re-measured and still passes: exit 0, no CAP001 line.
