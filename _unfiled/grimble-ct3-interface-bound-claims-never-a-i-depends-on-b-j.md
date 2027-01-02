+++
id = "01MBAN9Y16ACZ2FBHZC3BQ6FT5"
title = "grimble: CT3 interface-bound claims: never A: I depends on B: J where ..., DECL015, blocks line on DECL010 (comptime.md 4, 11)"
type = "task"
category = "todo"
priority = "medium"
points = 8
parent = "01MBACM33QG0VES6135RPP9RAB"
reporter = "lognd"
created = "2027-01-02T07:37:25Z"
updated = "2027-01-02T07:37:25Z"
labels = ["comptime"]

[[acceptance]]
text = "Given never A depends on B where ... with a variable not bound to an interface, when it loads, then DECL015 quotes the claim and prints the rewritten claim as its fix"
bound = false

[[acceptance]]
text = "Given never A: I depends on B: J where attr K of A CMP attr K of B, when it loads, then the members are the ordered pairs of distinct implementers of I and J whose values satisfy the comparison, and a node with no such attr is an undecided member, never dropped"
bound = false

[[acceptance]]
text = "Given a node that lacks a member of an interface a claim reads, when DECL010 is raised, then its blocks line names each claim it cannot check for that node"
bound = false

[[acceptance]]
text = "Given a bound interface that does not declare the key, when it loads, then DECL015 names the interfaces that do"
bound = false

[[acceptance]]
text = "Given the CC equivalence property over random models, when the domain is the implementers, then members equal the twins"
bound = false
+++

Slice CT3 of docs/design/grimble/comptime.md section 11. Domain of a where claim = implementers of the bound interface; the unbound form is DECL015 with the rewritten claim as its fix; DECL010 names the claims it blocks.
