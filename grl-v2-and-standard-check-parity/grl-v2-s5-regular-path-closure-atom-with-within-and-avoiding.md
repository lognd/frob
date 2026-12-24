+++
id = "01MADZH0DDF0C730P6CCEQCNSF"
title = "GRL v2 S5: regular-path closure atom with within and AVOIDING"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTG0Z0TQGK3SN8VW9HXGT"
reporter = "lognd"
created = "2026-12-22T04:18:04Z"
updated = "2026-12-24T23:47:49Z"
labels = ["standalone"]

[[links]]
kind = "blocks"
target = "01MAN77AK3YWHZGSHKXQAB910Z"

[[acceptance]]
text = "reaches via regular path expressions with within N and AVOIDING clause, product-automaton evaluation, walk semantics, budget truncation yields Unresolved(budget); FLOW007 cycle rule with canonical representative and VMOD018 pass examples"
bound = false

[[acceptance]]
text = '`a REACHES b VIA depends+ AVOIDING q: Node where q.kind = "queue"` works on nodes'
bound = false

[[acceptance]]
text = '`d REACHES r VIA move+ AVOIDING f: State where f.name = "failed"` works on the states of an entity (rule BANK002 in 04-worked-example.grl)'
bound = false

[[acceptance]]
text = "A two-place `let` after VIA is a compile error that says why"
bound = false
+++

Standalone: GRL v2 design (docs/design/shared/grl-v2, branch design/grl-v2) roadmap slice S5: closure atom with AVOIDING
