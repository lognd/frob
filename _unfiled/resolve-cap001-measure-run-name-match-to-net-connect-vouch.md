+++
id = "01MB6HQ2HYDZ49XDMMSZQVM0VW"
title = "Resolve CAP001: Measure::run name-match to net.connect, vouch flate2 as a pure dependency"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-31T17:17:43Z"
updated = "2027-01-01T09:34:41Z"
labels = ["standalone"]

[[acceptance]]
text = "frob check reports no CAP001 for Measure.run net.connect or flate2 unvouched-dependency"
bound = true
+++

Standalone: CI frob check has two required-unresolved CAP001 findings at node frob; fix in code and pack data instead of accepts
