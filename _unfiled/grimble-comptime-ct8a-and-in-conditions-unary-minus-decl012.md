+++
id = "01MBBB3WF18BFXKP3RH66E1038"
title = "grimble comptime CT8a: > and >= in conditions, unary minus, DECL012 for a quantifier variable named like a node (comptime.md 11.8)"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MBACM33QG0VES6135RPP9RAB"
reporter = "lognd"
created = "2027-01-02T13:58:32Z"
updated = "2027-01-02T13:58:32Z"

[[acceptance]]
text = "Given a where condition 'attr layer of A > attr layer of B', when the model is checked, then it is judged as the swapped '<' form is and is written back as written"
bound = false

[[acceptance]]
text = "Given '-attr delay of A < 0s' on a node with a quantity delay, when checked, then the negation is evaluated exactly and a date operand is a DECL006 error"
bound = false

[[acceptance]]
text = "Given 'some io: crate_node where attr layer of io > 3' and a node named io, when checked, then DECL012 names the node and shows the renamed quantifier"
bound = false

[[acceptance]]
text = "Given the same model with its files in shuffled order, when a fail rule with a witness is checked, then the output is identical and names the same first witness"
bound = false
+++

Half of CT8 plus CT7a deferrals; the rest is recorded in comptime.md 11.8.
