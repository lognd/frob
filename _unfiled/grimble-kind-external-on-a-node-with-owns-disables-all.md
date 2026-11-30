+++
id = "01M8MA2XBXMHP0RQ4VVX5HAS9X"
title = "grimble: kind external on a node with owns disables all capability rules"
type = "bug"
category = "done"
outcome = "done"
priority = "critical"
points = 5
reporter = "lognd"
created = "2026-11-29T18:46:39Z"
updated = "2026-11-30T06:28:59Z"
labels = ["no-story"]

[[acceptance]]
text = "Given a node of kind external that owns code when the model is checked then MDL008 is an Error and capability rules still apply to the code"
bound = true
+++

F2: make external + owns an MDL error. (no parent story: found by security audit 16, report at scratchpad audit-16/report.md.)
