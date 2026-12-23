+++
id = "01MA66P7P10ZVZVHKD7TTT7E5Z"
title = "Train as the only landing path with pipelined CI (throughput c4)"
type = "task"
category = "todo"
priority = "medium"
points = 8
parent = "01MAGAR1Q8HHMK4RHBMC5F8954"
reporter = "lognd"
created = "2026-12-19T03:49:19Z"
updated = "2026-12-23T03:38:45Z"
labels = ["standalone"]

[[acceptance]]
text = "the train is the only landing path, uses the fast gate as its union check, lands the next batch without waiting for CI and bisects when CI goes red"
bound = false
+++

Standalone: throughput plan docs/design/shared/throughput.md c4
