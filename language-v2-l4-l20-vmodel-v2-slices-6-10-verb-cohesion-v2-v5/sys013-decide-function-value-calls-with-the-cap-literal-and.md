+++
id = "01MAD6TG64XDB8QZ25EHH3WNMF"
title = "SYS013: decide function-value calls with the CAP literal and argument-flow analysis"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PT6WWD7NS2KGW2ARP70E1"
reporter = "lognd"
created = "2026-12-21T21:06:20Z"
updated = "2026-12-23T17:42:08Z"
labels = ["standalone"]

[[acceptance]]
text = "SYS013 skips a LocalValue call edge decided by literal_functions or the whole-tree argument flow; fewer unresolved-edge edges per node; tests pin a decided and an undecided case"
bound = false
+++

Standalone: SYS013 reports every call through a function value the CAP rules already decide as an unplaced edge; reuse the same decision so those edges stop being required-unresolved
