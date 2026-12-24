+++
id = "01MAMEJ9P10JRPZ2CZWEVJSH7C"
title = "Add *macos* to [land] ci_ignore so a red macos.yml check on main's tip cannot block lands"
type = "task"
category = "todo"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-24T16:36:21Z"
updated = "2026-12-24T16:36:21Z"
labels = ["standalone"]

[[acceptance]]
text = "macos.yml checks attach to main's tip; ci_ignore lists *macos* and a red macOS check no longer blocks a land to main"
bound = false
+++

Standalone: follow-up of the ci/cd speed work
