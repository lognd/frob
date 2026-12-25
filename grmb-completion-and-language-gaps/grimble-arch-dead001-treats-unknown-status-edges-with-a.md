+++
id = "01M7EXW5KPAM43SNE80SEY4N5D"
title = "grimble-arch: DEAD001 treats Unknown-status edges with a target as May"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-11-15T06:21:21Z"
updated = "2026-12-25T14:47:39Z"
labels = ["no-story"]

[[acceptance]]
text = "A function that only an edge of status Unknown reaches is counted in `not_judged` and never reported as dead"
bound = false

[[acceptance]]
text = "DEAD001 does not judge functions of a language whose reader records no calls: a used SCSS `@function` gives no finding, with a fixture"
bound = false
+++

Audit: the notes `frob-audit-grimble-crunk` L11 (~7NY6AGA). crates/grimble-arch/src/dead.rs:156 'Status::Unknown => {}'. Remedy: treat as May (Unresolved, EdgeUnknown).

Why this text is new: L25 (~EF314ME) names what cannot be judged; the word is `not_judged`. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
