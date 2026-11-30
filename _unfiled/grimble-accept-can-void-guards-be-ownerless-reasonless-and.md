+++
id = "01M8MA2XQW5MY4JRABF39CKVKD"
title = "grimble: accept can void guards, be ownerless, reasonless and permanent"
type = "bug"
category = "done"
outcome = "done"
priority = "critical"
points = 5
reporter = "lognd"
created = "2026-11-29T18:46:39Z"
updated = "2026-11-30T06:32:57Z"
labels = ["no-story"]

[[acceptance]]
text = "Given an accept without owner, reason or inside the horizon, or one that silences nothing, when the model is checked then it is an error or CAP009; an expired accept is CAP007 and the use is enforced again"
bound = true
+++

F3: one accept shape with owner/until cap; guard rules not acceptable; unused accept is an error. (no parent story: found by security audit 16, report at scratchpad audit-16/report.md.)
