+++
id = "01MBA8SZSTJNVBDGK96YY36KJ5"
title = "Cut frob check warm time: skip the discarded error-flow stage and cache history facts"
type = "task"
category = "todo"
priority = "medium"
points = 3
reporter = "lognd"
created = "2027-01-02T03:58:59Z"
updated = "2027-01-02T03:58:59Z"
labels = ["standalone"]

[[acceptance]]
text = "Given an unchanged tree, when frob check runs a second time, then the error-flow stage and the history fact pass are lookups or skipped and the warm run is faster with identical findings"
bound = false
+++

Standalone: CI profile budget breach on frob check warm; perf fix
