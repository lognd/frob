+++
id = "01MBACM33QG0VES6135RPP9RAB"
title = "grimble: declared attr types, interfaces and load-time fns (comptime.md CT0 to CT10)"
type = "task"
category = "todo"
priority = "medium"
points = 8
reporter = "lognd"
created = "2027-01-02T05:05:40Z"
updated = "2027-01-02T06:16:07Z"
labels = ["comptime", "standalone"]

[[acceptance]]
text = 'Given a model with declare attr layer: int and a node writing attr layer = "3", when grimble check runs, then DECL003 is reported at the value with the declaring line as the second location, and nothing else about that node is checked'
bound = false

[[acceptance]]
text = "Given interface crate_node { attr layer: int; } and a node that writes implements crate_node; without attr layer, when grimble check runs, then DECL010 names the node, the interface and every missing member, and the claims over crate_node report that node as blocked, never as passing"
bound = false

[[acceptance]]
text = "Given a node that sets attr layer without implementing crate_node, when grimble check runs, then DECL013 is reported and the node is not silently outside claim crate_fence"
bound = false

[[acceptance]]
text = "Given the 19 sample messages M1 to M19 of comptime.md 6.4 as golden fixtures, when the golden test runs, then each rendered message matches its fixture byte for byte"
bound = false

[[acceptance]]
text = "Given a fn whose body misuses a parameter and that no claim calls, when grimble check runs, then the DECL error is reported once at the body; and given a call with an argument of the wrong declared type, then the error is at the call with no frame from the fn body"
bound = false

[[acceptance]]
text = "Given the same model with its files in shuffled order, when it is loaded twice, then the output and the evaluation cache key are identical, and a fixture that needs more than eval_steps steps fails with EVAL001 naming the construct and the knob"
bound = false
+++

Standalone: owner request: comptime expressivity, typed attrs and traits with clear errors; design in docs/design/grimble/comptime.md
