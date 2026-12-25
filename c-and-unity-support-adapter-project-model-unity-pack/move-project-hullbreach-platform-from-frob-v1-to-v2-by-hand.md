+++
id = "01M44YR1K4ZHCCD101RP2H17KX"
title = "Move project-hullbreach platform from frob v1 to v2 by hand"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01M44YQS4CNZM54P067GJVPDC0"
reporter = "lognd"
created = "2026-10-05T02:37:05Z"
updated = "2026-12-25T14:47:05Z"
persona = "a hullbreach maintainer"
capability = "migrate the platform project from frob v1 to v2"
outcome_text = "the platform repo is governed by the current frob"
idempotency_key = "d94-migplat"
scope = ["docs/migration/**", "notes/**"]

[[acceptance]]
text = "`frob check` under v2 differs from v1 only by explained entries, and each gap has a linked ticket"
bound = false
+++

No `migrate` command exists: `frob init`, import chosen tickets, rewrite directives to `accept`/`exempt`, in a scratch clone first.

Why this text is new: FL23: `migrate` exists nowhere; the criteria still run `frob migrate`. Decided in FL23, FL22 (docs/design/shared/open-points-2026-12/04-frob.md#fl23, #fl22). The old text stands in the history of this ticket.
