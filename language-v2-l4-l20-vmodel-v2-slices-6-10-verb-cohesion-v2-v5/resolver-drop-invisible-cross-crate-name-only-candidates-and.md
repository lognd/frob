+++
id = "01MAD95A3DMZ051F86JQVE362S"
title = "Resolver: drop invisible cross-crate name-only candidates and type macro-argument local calls"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PT6WWD7NS2KGW2ARP70E1"
reporter = "lognd"
created = "2026-12-21T21:47:11Z"
updated = "2026-12-23T17:42:08Z"
labels = ["standalone"]

[[acceptance]]
text = "a method of another crate with no pub is not a name-only candidate; a call to a local variable or nested fn inside a std macro is a local binding, not a Dynamic gap; negative tests keep public candidates and unknown shapes May"
bound = false
+++

Standalone: reduce name-only May call fan-outs that leave SYS013 and CLAIM003 unresolved
