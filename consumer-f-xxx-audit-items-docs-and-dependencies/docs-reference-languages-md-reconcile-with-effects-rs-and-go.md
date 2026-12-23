+++
id = "01M7EXW5FC9R32A0DY62EP16KA"
title = "docs/reference/languages.md: reconcile with effects.rs and go.rs; name duplicate effects impls"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01M67VDQ8WGS0SYG4J4NFXNQJE"
reporter = "lognd"
created = "2026-11-15T06:21:21Z"
updated = "2026-12-23T03:43:03Z"
labels = ["no-story"]

[[acceptance]]
text = "languages.md cells match the code"
bound = false

[[acceptance]]
text = "gob-dev gen all --check passes"
bound = false
+++

Audit: ~/projects/frob-audit-grimble-crunk.md L6. languages.md lists rust/python/typescript effects Gap though crates/grimble-check/src/effects.rs:113-123 implements them; go visibility Gap though go.rs:9 implements it. Two effects implementations exist (grimble-check/effects.rs and grimble-lints/neat/effects.rs). Likely generated: fix the source table.
