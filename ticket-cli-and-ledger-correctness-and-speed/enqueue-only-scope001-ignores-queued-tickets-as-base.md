+++
id = "01MA65B0EX90C8JEPC31BNWGR6"
title = "Enqueue-only SCOPE001 ignores queued tickets as base"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAGAR2V3A5G3QWXKEM4AGEYB"
reporter = "lognd"
created = "2026-12-19T03:25:43Z"
updated = "2026-12-23T02:29:58Z"
labels = ["standalone"]

[[acceptance]]
text = "frob land --enqueue-only counts queued tickets as base for SCOPE001 so a stacked ticket (HB3 over HB2) is not refused until HB2 drains"
bound = false
+++

Standalone: Owner request 2026-12-19: red base CI blocks only main; friction from lithos log
