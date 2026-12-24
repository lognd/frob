+++
id = "01MADZGF0R19HXK50TC30DCPAM"
title = "GRL v2 S1: forbid/require surface syntax with find/where sugar and pack migration"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTG0Z0TQGK3SN8VW9HXGT"
reporter = "lognd"
created = "2026-12-22T04:17:46Z"
updated = "2026-12-24T23:47:34Z"
labels = ["standalone"]

[[links]]
kind = "blocks"
target = "01MAN7755C6D80HTDCJR2YW0RN"

[[acceptance]]
text = "frob parses 'for x: Kind forbid|require ... report' and v1 find/where as sugar to one AST; frob rule fmt migrates every shipped .grl pack with no behavior change; golden tests for GRL020; no change in findings on the std mdtest corpus"
bound = false

[[acceptance]]
text = "No shipped rule and no example uses the first surface"
bound = false

[[acceptance]]
text = "The old forms are errors that print the new form"
bound = false
+++

Standalone: GRL v2 design (docs/design/shared/grl-v2, branch design/grl-v2) slice S1: new forbid/require surface keeps the v1 engine
