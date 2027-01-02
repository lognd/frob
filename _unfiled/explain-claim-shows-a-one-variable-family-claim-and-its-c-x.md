+++
id = "01MBBGCJZ1V89WHNWE4QSMRW9H"
title = "explain claim shows a one-variable family claim and its C[X] members"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MBACM33QG0VES6135RPP9RAB"
reporter = "lognd"
created = "2027-01-02T15:30:43Z"
updated = "2027-01-02T15:30:43Z"

[[acceptance]]
text = "Given a model with never A: I uses ATOM where EXPR, when grimble explain claim C runs, then it prints the interface, its implementers, each member verdict and the implementers the where excluded"
bound = false

[[acceptance]]
text = "Given the same model, when grimble explain claim C[X] runs, then it prints that one member with its verdict and a next line"
bound = false
+++

CT5 deferred: family claims were unknown to explain claim. GRL twin deferred, see comptime.md 11.9.
