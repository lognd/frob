+++
id = "01MAPTAK9XP0253VXV733F4FG3"
title = "`ticket plan`: one ticket for each thing the model still owes"
type = "story"
category = "todo"
priority = "medium"
points = 8
parent = "01M4FDAD29CBF7S4EM2FKR5TXQ"
reporter = "lognd"
created = "2026-12-25T14:40:21Z"
updated = "2026-12-25T14:40:21Z"
idempotency_key = "open-2026-12-F26"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/frob/src/plan_cmd.rs", "crates/frob-pm/**", "crates/grimble/src/graph_cmd.rs", "crates/grimble-bind/src/plan.rs"]

[[links]]
kind = "blocked-by"
target = "01MA2YT4F28SV3BR6Z3224BNT8"

[[links]]
kind = "blocked-by"
target = "01MAN76WZVZRMN20HZW0AWK372"

[[links]]
kind = "blocked-by"
target = "01MAN772KRWYK1KS95SF27YVDP"

[[links]]
kind = "blocked-by"
target = "01MANDDNP0VRG3RP54A7B3K1PX"

[[links]]
kind = "blocked-by"
target = "01MANDE06G845K2P44V9EDE64N"

[[links]]
kind = "blocked-by"
target = "01MAPTAJNCX1X63Y5319VB48QF"

[[acceptance]]
text = "The model of FL26 gives the printed plan; a second run creates nothing"
bound = false

[[acceptance]]
text = "A shape, entity, boundary or flow that two or more planned steps use gets a small task of its own"
bound = false

[[acceptance]]
text = "The criteria are read from the model each time and never copied; one is met when nothing there is `planned` or `sorry` and its test passed in a full run that holds the ticket"
bound = false

[[acceptance]]
text = "PM038: `done` is refused while the thing owes something, is gone from the model, or the model cannot be read"
bound = false

[[acceptance]]
text = "The planner changes no model and no ticket that exists; what belongs to no goal needs `--parent`"
bound = false

[[acceptance]]
text = "Points are the number of outcomes owed, rounded up to the scale; a story with tasks below it gets none"
bound = false

[[acceptance]]
text = "A view that is drawn and not built owes its page; the list comes from the document between the programs (F31 (~VPRDXWY))"
bound = false

[[acceptance]]
text = "Whoever writes `sorry` again behind a built step makes it owed again; what a step uses is what the model ties to it (`per K`, a named flow, the entity it moves)"
bound = false
+++

A goal is an epic, a scenario a story, a step one task; what waits for what is read from the model. FKR5TXQ is its epic; `--from-design` and `--waves` go.

Words: ticket plan.

Rules: PM038.

Takes away: `frob ticket plan` `--apply` `--findings` `--from-design`.

Decided in FL26 (docs/design/shared/open-points-2026-12/04-frob.md#fl26). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F26.

no-story: the story behind it is the decision page; this ticket builds one part of it.
