+++
id = "01MBAK7H2PZJG9H7VS5H9TF1R7"
title = "grimble: CT2 interfaces: interface, optional, implements, DECL007/010/013/016/018/019, explain interface (comptime.md 4, 11)"
type = "task"
category = "todo"
priority = "medium"
points = 8
parent = "01MBACM33QG0VES6135RPP9RAB"
reporter = "lognd"
created = "2027-01-02T07:01:09Z"
updated = "2027-01-02T07:01:09Z"
labels = ["comptime"]

[[acceptance]]
text = "Given a node that writes implements I and lacks members of I, when it loads, then DECL010 lists every missing member with its type, and the members it has"
bound = false

[[acceptance]]
text = "Given a node that sets a key an interface declares without implementing it, when it loads, then DECL013 quotes the attr and gives one fix for each answer"
bound = false

[[acceptance]]
text = "Given a node that implements an interface but not one of its supers, when it loads, then DECL016 names the super and the fix"
bound = false

[[acceptance]]
text = "Given implements I written twice on one node (declaration and extend node count together), when it loads, then DECL018 names the first place"
bound = false

[[acceptance]]
text = "Given implements written in a pack file, when it loads, then DECL019 says the model that owns the node must write it"
bound = false

[[acceptance]]
text = "Given interfaces that extend each other in a cycle, when it loads, then DECL007 shows the cycle"
bound = false

[[acceptance]]
text = "Given an unknown interface in implements or in supers, when it loads, then MDL006 names the closest interface"
bound = false

[[acceptance]]
text = "Given interface and implements, when grimble fmt --check runs, then they round-trip"
bound = false

[[acceptance]]
text = "Given grimble explain interface [NAME], when run, then it lists members, implementers and any node that sets a member key without implementing"
bound = false
+++

Slice CT2 of docs/design/grimble/comptime.md section 11. Rule pages for DECL007/010/013/016/018/019 are sources only; gen owed.
