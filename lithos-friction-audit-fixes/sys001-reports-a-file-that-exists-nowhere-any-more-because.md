+++
id = "01MAPSFY6HQ0MX12QNF98PDSE4"
title = "SYS001 reports a file that exists nowhere any more, because `frob check` keeps an old list of files"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PTAHW0363AQKY03V5KGCK"
reporter = "lognd"
created = "2026-12-25T14:25:47Z"
updated = "2026-12-25T14:25:47Z"
idempotency_key = "friction-2026-12-25-ghostfile"
labels = ["no-story"]
scope = ["crates/gob-cache/**", "crates/frob-check/**", "crates/grimble-check/**", "crates/grimble-bind/src/eval.rs"]

[[acceptance]]
text = "A file that is deleted between two checks is in no finding of the second one"
bound = false

[[acceptance]]
text = "A test makes an untracked file during the first check, deletes it, and gets a clean second check through `frob check` and through `grimble check`"
bound = false

[[acceptance]]
text = "A message about a file that is not there cannot be printed: the place of a finding is looked up before it is reported"
bound = false
+++

A lock file lay in the worktree for a moment while a check ran. Since then `frob check --ticket` and `frob land` report it as an unowned file, although it is in no folder of the clone. `grimble check --only SYS001` does not report it. The name still stands in the shared cache of both programs, and nothing on the command line refreshes it.

From the notes of a repository that uses frob 0.533.12 and grimble on Windows (25 December 2026).

no-story: a repair, it needs no story.
