+++
id = "01M8MA2WPCK7061N01GGF4Y9D7"
title = "grimble: a code comment grimble:binds enrols any file into a privileged node"
type = "bug"
category = "done"
outcome = "done"
priority = "critical"
points = 5
reporter = "lognd"
created = "2026-11-29T18:46:38Z"
updated = "2026-11-30T06:28:36Z"
labels = ["no-story"]

[[acceptance]]
text = "Given a grimble:binds comment naming a node whose own owns does not reach the file when bound then the file is not enrolled and SYS003 is an Error"
bound = true
+++

F1: honour binds only for units already inside the node owns; else SYS003 Error. (no parent story: found by security audit 16, report at scratchpad audit-16/report.md.)
