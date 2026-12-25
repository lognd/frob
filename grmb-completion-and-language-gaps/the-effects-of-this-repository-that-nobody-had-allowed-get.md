+++
id = "01MAPTB1PK5WMSP1JNXBG9JG8Y"
title = "The effects of this repository that nobody had allowed get their permission"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-25T14:40:35Z"
updated = "2026-12-25T14:40:35Z"
idempotency_key = "open-2026-12-L24"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["design/model.grmb", "frob-baseline.toml", "crates/**"]

[[links]]
kind = "blocked-by"
target = "01MAPTAQPZ4YA6XHBJCEZQBTT7"

[[acceptance]]
text = "The baseline holds no CAP001 of this ticket any more"
bound = false

[[acceptance]]
text = 'Each new permission says why in one sentence; `net.connect("*")` is not among them'
bound = false

[[acceptance]]
text = "What several nodes need stands once, in the policy"
bound = false
+++

L16 (~EZQBTT7) makes every effect without a permission an Error. What turned red here stands in the baseline under this ticket. Each line gets a permission, a line in `policy small`, or the code stops doing it.

Rules: CAP001.

Decided in D58 (docs/design/shared/open-points-2026-12/03-language.md#d58). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key L24.

no-story: the story behind it is the decision page; this ticket builds one part of it.
