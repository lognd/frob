+++
id = "01MBAH824487KEMWJR9PFTD2RV"
title = "grimble: CT1 declared attr types: declare attr, DECL002/003/004/014, std declarations, explain attrs (comptime.md 3, 11)"
type = "task"
category = "todo"
priority = "medium"
points = 8
parent = "01MBACM33QG0VES6135RPP9RAB"
reporter = "lognd"
created = "2027-01-02T06:26:29Z"
updated = "2027-01-02T06:26:29Z"
labels = ["comptime"]

[[acceptance]]
text = "Given a model that writes an attr key no declare attr names, when it loads, then DECL002 names the key, shows the closest declared key and gives a fix line"
bound = false

[[acceptance]]
text = "Given an attr value of the wrong type (a string for an int, a bare word for a str, a value for a flag, a missing value for a non-flag, 3.5 for an int), when it loads, then DECL003 quotes the value with wants, got and fix"
bound = false

[[acceptance]]
text = "Given a value outside its declared range or string set, when it loads, then DECL004 lists the range or the allowed strings"
bound = false

[[acceptance]]
text = "Given a key declared twice, when it loads, then DECL014 shows both places, even with the same type"
bound = false

[[acceptance]]
text = "Given a quantity of the wrong dimension for its declared unit, when it loads, then UNIT002 names the declaration"
bound = false

[[acceptance]]
text = "Given a declare attr item, when grimble fmt --check runs, then it round-trips"
bound = false

[[acceptance]]
text = "Given the std keys the checker reads, when a model sets them, then they are declared by the std set and need no declaration"
bound = false

[[acceptance]]
text = "Given grimble explain attrs, when run, then it lists every declared key with type and place, and --suggest prints declare lines for undeclared keys"
bound = false
+++

Slice CT1 of docs/design/grimble/comptime.md section 11. Rule pages for DECL002/003/004/014 are sources only; gen owed.
