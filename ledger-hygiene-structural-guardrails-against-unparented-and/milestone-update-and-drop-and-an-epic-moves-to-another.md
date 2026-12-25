+++
id = "01MAPT9RP01AM18QZRFG70TPM9"
title = "`milestone update` and `drop`, and an epic moves to another version with a reason"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAFYZ3KAME3G2CMPTG2PQ9Z4"
reporter = "lognd"
created = "2026-12-25T14:39:53Z"
updated = "2026-12-25T14:39:53Z"
idempotency_key = "open-2026-12-F44"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/frob-pm/**", "crates/frob/src/ticket/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT92R8NW192ANAX614SC7T"

[[acceptance]]
text = "`milestone move EPIC VERSION --reason TEXT` moves an epic with everything open below it; first it prints what would move"
bound = false

[[acceptance]]
text = "`milestone update V --goal TEXT` and `milestone drop V --reason TEXT` work; a dropped one names what becomes of its epics. A milestone has a date only if something reads it; otherwise the field goes"
bound = false

[[acceptance]]
text = "`milestone show` names what does not fit the scope of this version, both ways, each with the line to write"
bound = false
+++

Today a milestone can be made and never changed: the date of 0.532.0 passed in October and still stands there.

Words: milestone move, update, drop.

Decided in FL27 (docs/design/shared/open-points-2026-12/04-frob.md#fl27). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F44.

no-story: the story behind it is the decision page; this ticket builds one part of it.
