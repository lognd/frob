+++
id = "01MAPSFWH110JSD75AF9M395BH"
title = "The base run of `frob land` misses a place that `frob check` finds on the same commit, so an old finding counts as new"
type = "bug"
category = "todo"
priority = "high"
points = 5
parent = "01MA2PTAHW0363AQKY03V5KGCK"
reporter = "lognd"
created = "2026-12-25T14:25:45Z"
updated = "2026-12-25T14:25:45Z"
idempotency_key = "friction-2026-12-25-basepass"
labels = ["no-story"]
scope = ["crates/frob-land/src/ratchet.rs", "crates/frob-check/**", "crates/gob-symbols/**"]

[[acceptance]]
text = "A test runs the base run and `frob check` on one commit with such a call and gets the same findings with the same fingerprints"
bound = false

[[acceptance]]
text = "The cause is written into the ticket"
bound = false

[[acceptance]]
text = "`frob land --dry-run` prints beside each new finding the old one of the same rule and file, and what differs"
bound = false
+++

On one commit `frob check` lists 19 places for a CAP001 finding and the base run of `frob land` lists 18. The missing one is a call of a closure inside a macro in a match guard: `Kind::Punct if matches!(text(t), ...)`. Deleting the caches of the base run and running it again gives 18 again, and both runs at the head see 19. Message and fingerprint therefore differ, and `land` refuses with one new finding that nobody made. The cause is not found; what is known is that the two runs do not analyse alike.

From the notes of a repository that uses frob 0.533.12 and grimble on Windows (25 December 2026).

no-story: a repair, it needs no story.
