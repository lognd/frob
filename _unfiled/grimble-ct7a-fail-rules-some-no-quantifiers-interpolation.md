+++
id = "01MBB6TY2956KY7W8NCEE8MA3W"
title = "grimble: CT7a fail rules, some/no quantifiers, interpolation, EVAL003 and DECL011 (comptime.md 11.7)"
type = "task"
category = "todo"
priority = "medium"
points = 8
parent = "01MBACM33QG0VES6135RPP9RAB"
reporter = "lognd"
created = "2027-01-02T12:43:47Z"
updated = "2027-01-02T12:43:47Z"
labels = ["no-story"]

[[acceptance]]
text = "Given a fail rule whose condition holds, when the model loads, then EVAL003 quotes the author's message with each interpolated value and names the first witness in sorted order"
bound = false

[[acceptance]]
text = "Given a fail rule whose condition does not hold, when the model loads, then nothing is printed"
bound = false

[[acceptance]]
text = "Given a short node name that matches two nodes, when an expression names it, then DECL011 lists both full names"
bound = false

[[acceptance]]
text = "Given some or no over an interface in a where, fn body or fail condition, when the model loads, then it is type-checked and evaluated over the implementers in sorted order"
bound = false
+++
