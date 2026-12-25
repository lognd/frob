+++
id = "01MAPSFYRYTC7HYTBYSY341BG9"
title = 'A long page is reported only in the log as "parse timed out", and its checks are silently missing'
type = "bug"
category = "todo"
priority = "medium"
points = 2
parent = "01MA2PTAHW0363AQKY03V5KGCK"
reporter = "lognd"
created = "2026-12-25T14:25:48Z"
updated = "2026-12-25T14:25:48Z"
idempotency_key = "friction-2026-12-25-mdtimeout"
labels = ["no-story"]
scope = ["crates/gob-languages/src/parse.rs", "crates/gob-symbols/src/**", "crates/frob-check/**"]

[[acceptance]]
text = "A file whose parse ran out of time stands in the result as not judged, with its name and the rules that miss it"
bound = false

[[acceptance]]
text = "It is read once per run, not seven times"
bound = false

[[acceptance]]
text = "A Markdown page of 1 MB is read within the limit on a computer with two other builds running, or the ticket says why not"
bound = false
+++

One page of decisions that grows with every ticket runs into the time limit of the parser at every landing, seven times per run. Nothing in the result says so (`crates/gob-languages/src/parse.rs`, `UnresolvedReason::TimedOut`).

From the notes of a repository that uses frob 0.533.12 and grimble on Windows (25 December 2026).

no-story: a repair, it needs no story.
