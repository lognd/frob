+++
id = "01MAJY11YCNKFEK3CQ5WMRCGKK"
title = "Split macOS build, smoke and release into a non-blocking best-effort path"
type = "task"
category = "todo"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-24T02:28:01Z"
updated = "2026-12-24T04:58:05Z"
labels = ["standalone"]

[[acceptance]]
text = "No gate or publish job waits for a macOS job"
bound = false
+++

Standalone: macOS runners stall CI and releases; split macOS build, smoke and publish out as a best-effort path
