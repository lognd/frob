+++
id = "01M625YJKQVSC5B2AJJRRKW0TB"
title = "org L4: remove area, component, points-N and milestone labels"
type = "task"
category = "todo"
priority = "low"
points = 5
parent = "01M61MHM8ER57BA9VVKXDTE2G7"
reporter = "lognd"
created = "2026-10-28T21:16:39Z"
updated = "2026-12-25T14:47:33Z"
idempotency_key = "org-L4"
labels = ["no-story"]
scope = ["crates/frob-pm/**"]

[[acceptance]]
text = "No retired label remains"
bound = false

[[acceptance]]
text = "Adding one is refused with the right command"
bound = false
+++

Labels stay free; a new one needs `--new-label`; tools keep `creates:GLOB` and `release:VERSION`. No PM vocabulary rule.

Why this text is new: FL27: free labels, no planning rule, `creates:` stays. Decided in FL27 (docs/design/shared/open-points-2026-12/04-frob.md#fl27). The old text stands in the history of this ticket.
