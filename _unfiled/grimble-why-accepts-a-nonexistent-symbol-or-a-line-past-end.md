+++
id = "01M9PV5ZVRKCVKYK3B9J6C84MV"
title = "grimble why accepts a nonexistent symbol or a line past end of file and answers 'allowed'"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-13T04:39:36Z"
updated = "2026-12-15T15:35:00Z"
labels = ["no-criteria"]
+++

Repro in C:/t/pilot5/shortener: grimble why src/shortener/api.py::nonexistent --text prints 'allowed' rc 0; grimble why src/shortener/api.py:9999 --text prints 'allowed' rc 0, while nofile.py:3 correctly errors E-USAGE. Also 'allowed' carries no explanation (which node, grant or rule). Expected usage error for an unknown symbol or out-of-range line, and the allowing node/grant named.
