+++
id = "01MA4C4TRWFJAX0SK67A8S2DC5"
title = "work-truth W2: design page register (pages.toml) and cargo dev pages report for WORK020 and header status"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MAGAR67NSPJH9BMN0FYNVP8Y"
reporter = "lognd"
created = "2026-12-18T10:46:12Z"
updated = "2027-01-01T15:24:17Z"
labels = ["standalone"]

[[acceptance]]
text = "Given docs/design/pages.toml, when cargo dev pages runs, then it reports WORK020 for a design page missing from the register or a register row with no file, and a status mismatch between a page header and its register row, and never fails the run"
bound = true

[[acceptance]]
text = "From the older slice ticket ~QJ0VEV1: pages.toml exists, WORK020 and WORK021 report without blocking, and the header Status check runs"
bound = true
+++

Standalone: work-truth.md slice W2 (read-only report, nothing blocks)
