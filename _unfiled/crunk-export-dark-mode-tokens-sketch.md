+++
id = "01M96J7J5YTBVTY4C58TFT4Q69"
title = "crunk: export dark-mode tokens (sketch)"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PT9FREMZ9KWERVWS4T09B"
reporter = "lognd"
created = "2026-12-06T20:55:19Z"
updated = "2026-12-23T08:47:13Z"
+++

From audit-18 crunk-pilot. Sketch: tokens.css export emits a prefers-color-scheme: dark block (and [data-theme=dark]) from the spec's per-mode palette, same variable names, only changed values. COLOR001 already checks every mode. Needs the spec to define the dark token shape before export; not started.
