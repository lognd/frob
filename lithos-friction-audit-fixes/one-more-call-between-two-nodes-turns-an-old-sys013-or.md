+++
id = "01MAPSFVYP098143T7KTXFF2PW"
title = "One more call between two nodes turns an old SYS013 or CAP001 finding into a new one, and the landing stops"
type = "bug"
category = "todo"
priority = "high"
points = 3
parent = "01MA2PTAHW0363AQKY03V5KGCK"
reporter = "lognd"
created = "2026-12-25T14:25:40Z"
updated = "2026-12-25T14:25:40Z"
idempotency_key = "friction-2026-12-25-sys013key"
labels = ["no-story"]
scope = ["crates/grimble-bind/src/edges.rs", "crates/grimble-bind/src/caps/**", "crates/gob-rules/src/**"]

[[acceptance]]
text = "Two trees that differ in one more call from node A to node B give SYS013 the same fingerprint, and the message still shows the count and the edges"
bound = false

[[acceptance]]
text = "The same for CAP001 when one more place in a node uses a permission that was already reported for it"
bound = false

[[acceptance]]
text = "A pair or a permission that was not reported before is still new"
bound = false
+++

The fingerprint of a finding is made of rule, file and message (`crates/gob-rules/src/baseline.rs`), and the message of SYS013 counts and lists the edges (`crates/grimble-bind/src/edges.rs`: `{n} edge(s) from A to B ...`). A pair with 19 undeclared edges that gets one more is a new finding for `land`, although the pair was reported before. CAP001 lists its places in the same way. FL22 (key F18 of the plan "open points") later counts per place; until then every change that adds such a call is stuck.

From the notes of a repository that uses frob 0.533.12 and grimble on Windows (25 December 2026).

no-story: a repair, it needs no story.
