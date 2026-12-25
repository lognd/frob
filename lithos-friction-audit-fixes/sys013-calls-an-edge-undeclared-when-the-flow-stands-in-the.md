+++
id = "01MAPSFZAM1PXPYTH5PQM081A0"
title = "SYS013 calls an edge undeclared when the flow stands in the model in the old form with an arrow"
type = "bug"
category = "todo"
priority = "medium"
points = 2
parent = "01MA2PTAHW0363AQKY03V5KGCK"
reporter = "lognd"
created = "2026-12-25T14:25:48Z"
updated = "2026-12-25T14:25:48Z"
idempotency_key = "friction-2026-12-25-arrows"
labels = ["no-story"]
scope = ["crates/grimble-bind/src/edges.rs", "crates/grimble-model/src/**"]

[[acceptance]]
text = "While a model file has lines that cannot be read, SYS013 says so in its message, with the first of these lines when it names the two nodes"
bound = false

[[acceptance]]
text = "`grimble check` prints the error about the unreadable line before the findings that follow from it"
bound = false

[[acceptance]]
text = "A test with one arrow line and three edges shows both"
bound = false
+++

`flow NAME : A -> B` is no longer a flow, so its line is a hole in the model. A repository with about 200 such lines gets about 1,000 SYS013 findings that all say "with no flow", and only a line of `grimble fmt` names the real cause. The first repair people try is a second flow beside the broken one.

From the notes of a repository that uses frob 0.533.12 and grimble on Windows (25 December 2026).

no-story: a repair, it needs no story.
