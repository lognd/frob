+++
id = "01MAF11NH81ZR09V1632CR30H9"
title = "Add C++ symbol, call-graph and receiver typing for classes, namespaces, overloads and templates"
type = "task"
category = "done"
outcome = "fixed"
priority = "medium"
points = 8
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-22T14:03:53Z"
updated = "2026-12-23T04:28:59Z"

[[acceptance]]
text = "CAdapter resolves C++ methods, namespaces, overloads and templates into symbols with call edges and receiver types (fidelity above F1 for the covered constructs); fixtures show a member call to a library function is typed, not NameOnly"
bound = false
+++
