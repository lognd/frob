+++
id = "01MA66P0FFJ4QCNA6JH0P0JKSZ"
title = "CI: nextest retries and flaky list (throughput a6)"
type = "task"
category = "todo"
priority = "high"
points = 1
parent = "01MAGAR54YDQTVZHSXT30KA66Z"
reporter = "lognd"
created = "2026-12-19T03:49:12Z"
updated = "2026-12-25T02:39:03Z"
labels = ["standalone"]

[[acceptance]]
text = "nextest ci profile has retries=1 and flaky tests are listed in the junit report and CI summary"
bound = false

[[acceptance]]
text = "A test that passed only on the second try gets one ticket with an owner, not one per run"
bound = false
+++

Standalone: throughput plan docs/design/shared/throughput.md a6
