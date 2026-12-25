+++
id = "01MAPTASNECSM4RJTDBN52KMQ0"
title = "Who may use which package, and where a function has to stand: two tables"
type = "story"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTG0Z0TQGK3SN8VW9HXGT"
reporter = "lognd"
created = "2026-12-25T14:40:27Z"
updated = "2026-12-25T14:40:27Z"
idempotency_key = "open-2026-12-L27"
labels = ["no-story", "design:open-points-2026-12", "creates:rules/**"]
scope = ["packs/**", "crates/gob-plan/**", "crates/frob/src/owners.rs", "crates/gob-dev/tests/it/**", "frob.toml", "rules/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT9JM0B29BYJRQ2FC7Y93F"

[[links]]
kind = "blocked-by"
target = "01MAPTA65VKWYB79PSN7R880N0"

[[links]]
kind = "blocked-by"
target = "01MAPTAA29EW9E6TASSKZ89MH0"

[[acceptance]]
text = "INV002 names the package with everything in it, whatever sign stands between the parts: `serde` covers `serde::de` and not `serde_json`; `-` counts as `_`; a `*` may stand inside one part"
bound = false

[[acceptance]]
text = "In Rust a path such as `gix::open()` without a `use` is an import too"
bound = false

[[acceptance]]
text = "A row says `package`, `files`, `except` and `because`, and the message prints the reason"
bound = false

[[acceptance]]
text = "The findings of today's rows are the same before and after; a difference is listed in the ticket"
bound = false

[[acceptance]]
text = "`rules/home.grl` with REPO001 and its rows take the place of `crates/frob/src/owners.rs` and `owner_fns.rs`; what `layering.rs` says about owned packages becomes rows of INV002, and only the layers of the charter stay there; `[[owner]]` is an unknown table"
bound = false

[[acceptance]]
text = "`symbol list WORDS` also searches the reasons of both tables, so an agent finds the function that exists already"
bound = false
+++

`[invariants] forbid_imports` becomes `[[tables.forbidden_import]]`, read by INV002, a rule file that ships. The nine `[[owner]]` rows of this repository become `[[tables.home]]`, read by its own rule REPO001.

Words: forbidden_import, home, module.

Rules: INV002 REPO001.

Decided in D56 (docs/design/shared/open-points-2026-12/03-language.md#d56). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key L27.

no-story: the story behind it is the decision page; this ticket builds one part of it.
