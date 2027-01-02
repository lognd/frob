+++
id = "01MBASPG0AG43JNHT831WKPCW3"
title = "grimble: CT4 expressions in where: and, or, not, constants, in, several keys, reflection, has; DECL006, DECL017 (comptime.md 2.4, 11)"
type = "task"
category = "todo"
priority = "medium"
points = 8
parent = "01MBACM33QG0VES6135RPP9RAB"
reporter = "lognd"
created = "2027-01-02T08:54:11Z"
updated = "2027-01-02T10:26:24Z"
labels = ["comptime", "no-story"]
scope = ["crates/grimble-model/**"]

[[acceptance]]
text = "Given a where claim written with and, or, not, constants, in [...], several keys, name/namespace/kind of and is, when it loads, then the members equal the ordered pairs of distinct nodes of the bound interfaces for which a reference evaluator of the expression holds, over random models"
bound = false

[[acceptance]]
text = "Given a where that is not a bool or an order over an unordered type or mixed types, when it loads, then DECL006 quotes the expression and prints here/wants/got/fix/see"
bound = false

[[acceptance]]
text = "Given a read of an optional or top-level key with no has guard, when it loads, then DECL017 quotes the read and prints the guarded where as its fix"
bound = false

[[acceptance]]
text = "Given a single-comparison where claim over one key, when it loads, then it behaves exactly as before CT4"
bound = false
+++
