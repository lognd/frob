+++
id = "01MBB1R5XYCW3NFXEGQC49F4QC"
title = "grimble: CT6a fn declarations, key<T>, definition checking, calls against signatures (DECL001, 005, 007, 008, 009, 012) (comptime.md 11)"
type = "task"
category = "todo"
priority = "medium"
points = 8
parent = "01MBACM33QG0VES6135RPP9RAB"
reporter = "lognd"
created = "2027-01-02T11:14:54Z"
updated = "2027-01-02T11:14:54Z"
labels = ["no-story"]

[[acceptance]]
text = "Given a model with fn items, when it loads, then every body is type-checked once against its signature, even with zero callers"
bound = false

[[acceptance]]
text = "Given a call with the wrong argument count or an argument that breaks the parameter bound, when the model loads, then DECL005 or DECL009 is reported at the call against the signature with no body frame"
bound = false

[[acceptance]]
text = "Given fns that call each other, a non-hermetic word, or a parameter named as a node, when the model loads, then DECL007, DECL008 or DECL012 is reported with here, fix and see"
bound = false
+++
