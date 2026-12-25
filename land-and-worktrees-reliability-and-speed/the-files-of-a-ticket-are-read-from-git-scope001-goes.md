+++
id = "01MAPT9PPBZ44X6ZVAB6F25WV2"
title = "The files of a ticket are read from git; SCOPE001 goes"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAGAR1Q8HHMK4RHBMC5F8954"
reporter = "lognd"
created = "2026-12-25T14:39:51Z"
updated = "2026-12-25T14:39:51Z"
idempotency_key = "open-2026-12-F37"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/frob-lease/src/rules/**", "crates/frob-check/src/scope.rs", "packs/std/**", "docs/contributing/agents.md", "docs/design/frob/tickets.md"]

[[links]]
kind = "blocked-by"
target = "01MAPT905878VPJXAJ6A4ARQGS"

[[acceptance]]
text = "`work --next` and the board compare the files of the tries, not the globs of the tickets, as soon as a try exists"
bound = false

[[acceptance]]
text = "The packet for a reviewer says how many files lie outside the named ones, and which"
bound = false

[[acceptance]]
text = "SCOPE001, its pack rule, `lease widen` and `--from-diff` are gone with their pages; `agents.md` and `tickets.md` no longer ask to widen"
bound = false

[[acceptance]]
text = '`ticket new --touches GLOB` and `ticket update --add-touches/--remove-touches` take the place of `--scope`, `--new-scope` and the label `creates:`, and each answer says "a guess, it limits nothing". A ticket without named files can start; `frob next` asks for them only where they decide the order'
bound = false
+++

Small point 17 of page 04. The files named before the work are a guess: 1,350 of 2,044 tickets changed them while they were being worked on. From the first push on the files of the try are read from git, and the lists are sorted by them.

Rules: SCOPE001.

Takes away: `frob lease widen`.

Decided in FL16 (docs/design/shared/open-points-2026-12/04-frob.md#fl16). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F37.

no-story: the story behind it is the decision page; this ticket builds one part of it.
