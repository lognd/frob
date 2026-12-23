+++
id = "01MA66P51DS0M8GDRG18E4NFRH"
title = "Gen bootstrap placeholder for missing embedded pages (throughput b5)"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01M4D6NB00MBEV0PRHN15CXZP8"
reporter = "lognd"
created = "2026-12-19T03:49:17Z"
updated = "2026-12-23T09:14:09Z"
labels = ["standalone"]

[[acceptance]]
text = "a missing embedded page at build time builds as a placeholder that gen --check reports, so the first gen run does not fail"
bound = false
+++

Standalone: throughput plan docs/design/shared/throughput.md b5
