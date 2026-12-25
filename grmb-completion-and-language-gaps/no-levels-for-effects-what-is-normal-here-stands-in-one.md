+++
id = "01MAPTAQPZ4YA6XHBJCEZQBTT7"
title = "No levels for effects: what is normal here stands in one `policy`"
type = "story"
category = "todo"
priority = "medium"
points = 3
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-25T14:40:25Z"
updated = "2026-12-25T14:41:02Z"
idempotency_key = "open-2026-12-L16"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/grimble-bind/**", "crates/gob-caps/**", "crates/grimble-model/**", "crates/grimble/src/init.rs", "design/model.grmb"]

[[links]]
kind = "blocked-by"
target = "01MAPTA4MWR4FGHJ2TD5D7YEEB"

[[acceptance]]
text = "`use small;` gives a node what `policy small` lists; a line of a policy is unused only when no node that takes it needs it, and the finding stands at the policy"
bound = false

[[acceptance]]
text = "`grimble init` writes the policy from what the code uses"
bound = false

[[acceptance]]
text = "In this repository the uses that turn red go into the baseline under L24 (~BG9JG8Y)"
bound = false

[[acceptance]]
text = "An effect of a pack without a permission is an Error like one of the program; `verify` and `entry.api` are no effects and need none"
bound = false

[[acceptance]]
text = "A program or an extension that asks for `db.admin` needs its own line, also where files are opened as a database (D63)"
bound = false

[[acceptance]]
text = "`use small;` that comes or goes is one change of the node: its yes is `node:NAME`"
bound = false
+++

CAP001 and CAP002 are Errors for every effect of every pack. `severity` goes from effects, rows and the lock, with `[packs.severity]` and the softer values of `[grimble] unknowns`.

Words: policy, use.

Rules: CAP001 CAP002.

Takes away: `[packs] severity`.

Decided in D58 (docs/design/shared/open-points-2026-12/03-language.md#d58). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key L16.

no-story: the story behind it is the decision page; this ticket builds one part of it.
