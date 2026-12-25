+++
id = "01MAPSFXMVQZF0KKJ0RFEE3M0T"
title = "`frob check --ticket` cannot start grimble when a ticket touches many files: Windows error 206, command line too long"
type = "bug"
category = "todo"
priority = "medium"
points = 2
parent = "01MA2PTAHW0363AQKY03V5KGCK"
reporter = "lognd"
created = "2026-12-25T14:25:46Z"
updated = "2026-12-25T14:25:46Z"
idempotency_key = "friction-2026-12-25-argv"
labels = ["no-story"]
scope = ["crates/frob-check/src/sibling/**", "crates/grimble/src/**", "crates/crunk/src/**"]

[[acceptance]]
text = "The length of the command line does not depend on how many files the ticket touches"
bound = false

[[acceptance]]
text = "A test with 3,000 paths of 60 characters gets the report of the sibling on Windows and Linux"
bound = false
+++

frob passes each path of the ticket as its own `--ticket-scope PATH` (`crates/frob-check/src/sibling/spawn.rs`, `args`). Windows allows 32,767 characters, so a large ticket ends as SIB001. ~V0554N1 is the same limit in `frob test run`. When frob passes only the ticket and the base (key F31 of the plan "open points") the cause is gone.

From the notes of a repository that uses frob 0.533.12 and grimble on Windows (25 December 2026).

no-story: a repair, it needs no story.
