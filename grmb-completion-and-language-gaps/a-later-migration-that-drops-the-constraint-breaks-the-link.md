+++
id = "01MAPTATX6Q39JXZQ6QXTKWJCC"
title = "A later migration that drops the constraint breaks the link (VMOD024)"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-25T14:40:28Z"
updated = "2026-12-25T14:40:28Z"
idempotency_key = "open-2026-12-R03"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/grimble-bind/**"]

[[links]]
kind = "blocked-by"
target = "01MA2YT6CJ2CZZBMR5PS33HS5R"

[[links]]
kind = "blocked-by"
target = "01MAPTARCPX9AXCW4Q5YWJN5RY"

[[acceptance]]
text = "A later file that drops or renames the constraint or index, its column or its table makes the line VMOD024 and names that file"
bound = false

[[acceptance]]
text = "A file that creates it again under the same name makes the line good again"
bound = false

[[acceptance]]
text = "The files are read as SEC141 reads them: in the order of their numbers, and only what runs forwards"
bound = false
+++

`enforced_by "migrations/001.sql::one_charge"` counts only as long as no later file of the same folder takes it back.

Rules: VMOD024.

Decided in D59 (docs/design/shared/open-points-2026-12/03-language.md#d59). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key R03.

no-story: the story behind it is the decision page; this ticket builds one part of it.
