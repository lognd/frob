+++
id = "01MAD2C92MF34K12STQ9ZB3NXB"
title = "CAP001: effective visibility and shadowed callback params in ArgFlow"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2PT6WWD7NS2KGW2ARP70E1"
reporter = "lognd"
created = "2026-12-21T19:48:40Z"
updated = "2026-12-23T18:35:06Z"
labels = ["standalone"]

[[acceptance]]
text = "pub fns in test, example, bench, src/bin and bin-only files are decided by whole-tree callers; a callback shadowed by let x = x() resolves to the outer param; fail-closed kept for lib pub fns; tests added"
bound = false
+++

Standalone: CI has required-unresolved CAP001 opaque-value findings for callback parameters of pub fns in test/bin-only files and for shadowed callback params
