+++
id = "01MA66P6TDCTT2W7823PM4ABKW"
title = "Incremental frob check by content digest (throughput c1)"
type = "task"
category = "todo"
priority = "medium"
points = 8
parent = "01M4D6NB00MBEV0PRHN15CXZP8"
reporter = "lognd"
created = "2026-12-19T03:49:19Z"
updated = "2026-12-23T09:14:29Z"
labels = ["standalone"]

[[acceptance]]
text = "per-file rule results cached by content digest; check on a batch re-evaluates only the diff cone; full run stays on CI"
bound = false
+++

Standalone: throughput plan docs/design/shared/throughput.md c1
