+++
id = "01M1WJMD3TQM3XY04FW9BAGVE9"
title = "web: the code of a step that ends a stored thing removes its key"
type = "task"
category = "todo"
priority = "low"
points = 3
parent = "01M1WJMD1X14Z9P76XPX0QQ0NM"
reporter = "agent"
created = "2026-09-07T00:00:00Z"
updated = "2026-12-25T14:48:56Z"
aliases = ["T-4218"]
labels = ["v1-cluster:B3d", "triage:accepted", "no-story"]
scope = ["src/frob/strata"]

[[links]]
kind = "blocked-by"
target = "01MAPTAA29EW9E6TASSKZ89MH0"

[[acceptance]]
text = "A sign-out that leaves the key in `localStorage` is an Error at the step's code"
bound = false

[[acceptance]]
text = "The same step with `removeItem` of that key is clean; a key put together at run time is Unresolved"
bound = false
+++

`kept -> gone by system.signs_out.ok` on an entity held in the browser: the code of that step must remove the key it was written under. A web pack rule over `Effect` (`storage.write`, `storage.remove`). Needs L08 (~KZ89MH0).

Why this text is new: D46 gives the permission `storage`, D09 the states. Decided in D46 (docs/design/grimble/review-2026-12/01-decisions.md#d46). The old text stands in the history of this ticket.
