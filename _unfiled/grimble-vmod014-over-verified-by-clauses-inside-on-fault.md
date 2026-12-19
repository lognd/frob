+++
id = "01MA5B1N5CF8BEX7Y01W22CQZ0"
title = "grimble: VMOD014 over verified_by clauses inside on_fault bodies (vmodel slice 7b)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-18T19:46:14Z"
updated = "2026-12-19T01:08:59Z"
labels = ["standalone"]

[[acceptance]]
text = "A verified_by in a system or scenario on_fault body that cites a non-test unit fires VMOD014; clean fixture silent; rule docs and slice-7 status note updated"
bound = true
+++

Standalone: Vmodel slice 7b: evidence in an on_fault body is never bound, so a handler cited there passes silently
