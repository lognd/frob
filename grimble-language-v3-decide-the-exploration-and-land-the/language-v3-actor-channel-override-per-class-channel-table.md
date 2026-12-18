+++
id = "01MA301J8PJD31S6D6Q8FCPVTG"
title = "language v3: actor channel override, per-class channel table moved to data"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
parent = "01MA2YRZBT87P5XFCVEWKG0SQ7"
reporter = "lognd"
created = "2026-12-17T21:55:27Z"
updated = "2026-12-18T01:52:48Z"

[[links]]
kind = "blocked-by"
target = "01MA2YSN7BRXCCZRNF6W2E3V5N"

[[acceptance]]
text = "The class-to-channels table lives in a data file read by plan007 (no hard-coded kinds left in plan007.rs) and a pack fragment can add or extend a row"
bound = false

[[acceptance]]
text = "Parser accepts 'channel KIND, ...;' in an actor body; fmt prints it canonically and idempotently"
bound = false

[[acceptance]]
text = "An actor with no channel clause behaves exactly as today: the existing design/*.grmb corpus gives identical PLAN007 findings before and after"
bound = false

[[acceptance]]
text = "V3-C01 fires, with rule page and fixtures, when an impl realization kind is outside the actor's effective channels, and not otherwise"
bound = false

[[acceptance]]
text = "Tests cover default table, per-actor override, and pack-extended row"
bound = false
+++

Depends on: parser slice 01MA2YSN7BRXCCZRNF6W2E3V5N (blocked-by). Owner adopted 'channel' 2026-12-17 (decision row 7). Today PLAN007 (crates/grimble-bind/src/rules/plan007.rs) hard-codes: human actor needs ui/cli/api, external actor needs handler. Move that table to data, extensible by packs (a pack adds rows, never rules). Add an optional actor clause 'channel KIND, ...;' that overrides the table per actor. Default is today's table, so no existing file changes. New check V3-C01: an impl realization whose kind is outside the actor's channels.
