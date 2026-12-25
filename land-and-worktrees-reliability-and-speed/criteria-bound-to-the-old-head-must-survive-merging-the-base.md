+++
id = "01MA65B1ZX00JW9X1Q1891NPH1"
title = "Criteria bound to the old head must survive merging the base"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAGAR1Q8HHMK4RHBMC5F8954"
reporter = "lognd"
created = "2026-12-19T03:25:45Z"
updated = "2026-12-25T14:44:27Z"
labels = ["standalone"]

[[acceptance]]
text = "E-DONE-CRITERIA-UNBOUND does not reappear after merging the base"
bound = false
+++

PM036 and queue entries go, and builders commit no generated files. What remains: a proof bound before a base merge stays bound.

Why this text is new: FL27 drops PM036; FL15 drops the queue; FL11 ends generated files in tickets. Decided in FL27, FL15, FL11 (docs/design/shared/open-points-2026-12/04-frob.md#fl27, #fl15; docs/design/shared/throughput-2026-12/01-design.md#fl11). The old text stands in the history of this ticket.
