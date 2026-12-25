+++
id = "01MAPT9XPKMJQBDPP0ERRYJXZ6"
title = "What is left over of a ticket that has landed"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAGAR1Q8HHMK4RHBMC5F8954"
reporter = "lognd"
created = "2026-12-25T14:39:58Z"
updated = "2026-12-25T14:39:58Z"
idempotency_key = "open-2026-12-F52"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/frob-worktree/**", "crates/frob-land/**", "crates/frob/src/next_cmd.rs"]

[[links]]
kind = "blocked-by"
target = "01MAPT9GNT5H0525EZ2VXG6BM5"

[[acceptance]]
text = "Left over is a commit on a try of K, or only in the holder's worktree, that is no claim, not empty, more than generated files and has no copy on the landing branch"
bound = false

[[acceptance]]
text = "`frob next` shows it to whoever held the ticket when it landed, and to everybody when that claim is idle or gone, with one line for each of the two cases of FL16"
bound = false

[[acceptance]]
text = "After a revert a try of K that does not hold the revert joins no batch"
bound = false
+++

A ticket closes on what has landed. A commit that never landed must not get lost, and must not hold the ticket open.

Decided in FL16 (docs/design/shared/open-points-2026-12/04-frob.md#fl16). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F52.

no-story: the story behind it is the decision page; this ticket builds one part of it.
