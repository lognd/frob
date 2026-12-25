+++
id = "01M44YR210000KW1TS5WR4MGKG"
title = "Move project-hullbreach game from frob v1 to v2 by hand"
type = "task"
category = "todo"
priority = "medium"
points = 8
parent = "01M44YQS4CNZM54P067GJVPDC0"
reporter = "lognd"
created = "2026-10-05T02:37:05Z"
updated = "2026-12-25T14:48:18Z"
persona = "a hullbreach maintainer"
capability = "migrate the game project from frob v1 to v2"
outcome_text = "the game repo is governed by the current frob"
idempotency_key = "d94-miggame"
scope = ["docs/migration/**", "notes/**"]

[[links]]
kind = "blocked-by"
target = "01M44YQZF413Z6EMF7GYTBSVVT"

[[acceptance]]
text = "129 C# files parse, 274+17 tests are discovered, one EditMode run is recorded, each gap has a ticket"
bound = false
+++

By hand in a scratch clone, no `migrate`; unity pack switched by `[packs.unity]`; waivers become `accept`/`exempt`.

Why this text is new: FL23: no migrate; D57: one pack switch. Decided in FL23, FL22, D57 (docs/design/shared/open-points-2026-12/04-frob.md#fl23, #fl22; docs/design/shared/open-points-2026-12/03-language.md#d57). The old text stands in the history of this ticket.
