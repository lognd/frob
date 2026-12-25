+++
id = "01MAPSFZWFPGSA2B1Q720FWPJT"
title = "TESTQ001 reports a test that the compiler decides, and COV001 and DUP002 do not say what to do or where"
type = "bug"
category = "todo"
priority = "medium"
points = 2
parent = "01MA2PTAHW0363AQKY03V5KGCK"
reporter = "lognd"
created = "2026-12-25T14:25:49Z"
updated = "2026-12-25T14:25:49Z"
idempotency_key = "friction-2026-12-25-falsealarms"
labels = ["no-story"]
scope = ["crates/grimble-lints/**", "crates/frob-obligations/src/**", "crates/grimble-check/**"]

[[acceptance]]
text = "A test whose body casts a function to an explicit function pointer type is not reported by TESTQ001; one that only calls and ignores is"
bound = false

[[acceptance]]
text = "COV001 prints the comment to write, with the path and name filled in"
bound = false

[[acceptance]]
text = "DUP002 prints first and last line of the block in every copy"
bound = false
+++

A test that fixes the public signatures by casting functions to typed pointers fails to compile when one changes. TESTQ001 says it asserts nothing, so people add an empty assertion. The message of COV001 does not show the comment it wants. DUP002 says "62-token block identical up to renamed identifiers" without the lines of the block.

From the notes of a repository that uses frob 0.533.12 and grimble on Windows (25 December 2026).

no-story: a repair, it needs no story.
