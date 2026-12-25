+++
id = "01M7EXW5FC9R32A0DY62EP16KA"
title = "docs/reference/languages.md: reconcile with go.rs; name duplicate effects impls"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01M67VDQ8WGS0SYG4J4NFXNQJE"
reporter = "lognd"
created = "2026-11-15T06:21:21Z"
updated = "2026-12-25T14:42:02Z"
labels = ["no-story"]

[[acceptance]]
text = "languages.md cells match the code"
bound = false

[[acceptance]]
text = "gob-dev gen all --check passes"
bound = false
+++

Audit: ~/projects/frob-audit-grimble-crunk.md L6.  go visibility Gap though go.rs:9 implements it. Two effects implementations exist (gob-caps/src/effects.rs and grimble-lints/src/neat/effects.rs). Likely generated: fix the source table.

Why this text is new: Rust, Python and TypeScript effects are now 'Implemented' in the generated languages.md, and crates/grimble-check/src/effects.rs is gone (now crates/gob-caps/src/effects.rs). Go visibility and the two effects modules remain. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
