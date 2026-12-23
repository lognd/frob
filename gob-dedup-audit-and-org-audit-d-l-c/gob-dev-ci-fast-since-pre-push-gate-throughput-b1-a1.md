+++
id = "01MA66P18EYMJEN7QTANAPCWE9"
title = "gob-dev: ci --fast --since pre-push gate (throughput b1/a1)"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PTBG4GWBS2AMWM0FKXJZT"
reporter = "lognd"
created = "2026-12-19T03:49:13Z"
updated = "2026-12-23T18:35:06Z"
labels = ["standalone"]

[[acceptance]]
text = "cargo dev ci --fast --since REF runs fmt, typos, clippy and rustdoc on touched crates plus reverse deps, profile coverage and parity tests, and a scoped check; a parity test keeps its steps equal to CI's"
bound = false
+++

Standalone: throughput plan docs/design/shared/throughput.md b1
