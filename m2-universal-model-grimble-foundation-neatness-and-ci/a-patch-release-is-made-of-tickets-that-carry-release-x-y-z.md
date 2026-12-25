+++
id = "01MAPTAHEFA2RXY2AX3KB1SDTD"
title = "A patch release is made of tickets that carry `release:X.Y.Z`"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01M4065Y4N6DQG30TRSP2QNP8T"
reporter = "lognd"
created = "2026-12-25T14:40:19Z"
updated = "2026-12-25T14:40:19Z"
idempotency_key = "open-2026-12-F03"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/frob-release/**", "crates/frob-pm/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT9YZ9GMZFTR0RFCBSR4E7"

[[acceptance]]
text = "A ticket of another type with the label is refused"
bound = false

[[acceptance]]
text = "A copy that does not apply is a linked ticket K2 with the same label that `release cut` opens, started with `frob work K2 --from release/X.Y`; its landing is the commit on that branch"
bound = false

[[acceptance]]
text = "The release page lists the tickets from the commits, not from a hand-written list"
bound = false

[[acceptance]]
text = "A ticket with this label lands first and alone, also while landing has stopped (FL7)"
bound = false

[[acceptance]]
text = "A patch needs less than a release: its tickets stand on `release/X.Y`, the run there is green, and `check --release` finds nothing there that the last tag did not owe already; the state of `dev-next`, its epics and its repair tickets do not count"
bound = false

[[acceptance]]
text = "A version of an older line is refused with the name of the newest one"
bound = false
+++

Bugs, incidents, security and documentation, each landed on `dev-next` first and copied to `release/X.Y` with `cherry-pick -x`. The same command and the same run. Only the newest line gets patches.

Words: release:VERSION, --from.

Decided in FL14 (docs/design/shared/open-points-2026-12/04-frob.md#fl14). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F03.

no-story: the story behind it is the decision page; this ticket builds one part of it.
