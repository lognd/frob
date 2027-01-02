+++
id = "01MBAGMJFXEEH3M4B271Y49SF0"
title = "grimble: CT0 load-time error renderer and golden harness (comptime.md 6.3, 11)"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MBACM33QG0VES6135RPP9RAB"
reporter = "lognd"
created = "2027-01-02T06:15:50Z"
updated = "2027-01-02T06:15:50Z"
labels = ["comptime"]

[[acceptance]]
text = "Given a load-time error with a code of the DECL or EVAL family, when it is rendered, then the text is the headline plus labelled lines padded to 8 columns in the canonical label order, ending in a see line, byte for byte as comptime.md 6.3 shows"
bound = false

[[acceptance]]
text = "Given an EVAL error with more than 3 frames, when rendered without --verbose, then the first frame, one fold line naming the hidden count and the last frame are shown, and with --verbose every frame is"
bound = false

[[acceptance]]
text = "Given blocked items, when rendered, then each is listed once in sorted order under blocks, folded after 5 with a count; and the JSON keeps every one"
bound = false

[[acceptance]]
text = "Given a fixture .grmb with an error description and an expected text, when the golden test runs, then the output matches byte for byte and a one-space change in the expected file fails the test"
bound = false

[[acceptance]]
text = "Given a code that the DECL and EVAL registry does not list, when an error is built, then construction is refused and names the closest listed code"
bound = false
+++

Slice CT0 of the comptime epic. Rule structs for the DECL and EVAL families are declared by the slice whose check first raises each code (CT1), so no rule page exists that cannot fire.
