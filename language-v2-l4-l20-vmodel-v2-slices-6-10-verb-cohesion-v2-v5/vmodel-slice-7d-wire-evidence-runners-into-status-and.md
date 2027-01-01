+++
id = "01MB783XW4BFCTK0GFCN1678V2"
title = "vmodel slice 7d: wire evidence runners into status and closure"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01M9X0DR2MYFTZ6NM2JFKPF7ZV"
reporter = "lognd"
created = "2026-12-31T23:49:13Z"
updated = "2027-01-01T03:06:20Z"

[[acceptance]]
text = "Given [[evidence.runner]] declarations when vmodel status and closure count case evidence then each runner is one counted item, and stub and unselected cases are uncounted"
bound = true
+++

Wires grimble-bind runner.rs (7c) into vmodel_status case states and the plan closure slots.
