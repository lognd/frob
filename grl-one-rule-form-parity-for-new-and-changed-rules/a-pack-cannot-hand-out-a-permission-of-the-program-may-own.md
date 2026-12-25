+++
id = "01MAPT8TCW49DWSYCBN0P75YPW"
title = "A pack cannot hand out a permission of the program: `may own::process` covers `process.spawn`"
type = "security"
category = "todo"
priority = "high"
points = 3
parent = "01MAFWTG0Z0TQGK3SN8VW9HXGT"
reporter = "lognd"
created = "2026-12-25T14:39:22Z"
updated = "2026-12-25T14:40:44Z"
idempotency_key = "open-2026-12-L01"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/grimble-check/src/packs.rs", "crates/gob-packs/**", "crates/grimble-model/**", "crates/grimble-bind/src/caps.rs"]

[[links]]
kind = "blocked-by"
target = "01MAPT8PBAGJBZ1NB17R2Z5V4R"

[[acceptance]]
text = "A pack that declares a name of the core does not load; the Error stands at the line in the pack"
bound = false

[[acceptance]]
text = "`may NAME::ATOM` with an effect that pack does not have is MDL016 with the nearest name"
bound = false

[[acceptance]]
text = "A test holds the case: with that pack in place `may own::process` covers no `process.spawn`"
bound = false

[[acceptance]]
text = "`never web uses X` with an unknown X is the same MDL016"
bound = false
+++

`crates/grimble-check/src/packs.rs` takes a pack that declares an effect with a name of the core, and MDL008 is skipped for every name with a pack in front. So a pack called `own` with an effect `process` makes `may own::process` cover each `process.spawn`, although `may process` alone is refused. No pack from outside exists, so nobody is affected today. Close it before one does; L14 (~5D7YEEB) later removes this code path altogether.

Rules: MDL016 PACK004.

Decided in D57 (docs/design/shared/open-points-2026-12/03-language.md#d57). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key L01.

no-story: the story behind it is the decision page; this ticket builds one part of it.
