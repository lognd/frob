+++
id = "01MAPTAQ2NJCK4VG137YC4DKB4"
title = "`grimble pack update`, and one copy of every shipped pack"
type = "story"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTG0Z0TQGK3SN8VW9HXGT"
reporter = "lognd"
created = "2026-12-25T14:40:24Z"
updated = "2026-12-25T14:40:24Z"
idempotency_key = "open-2026-12-L15"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/gob-packs/**", "crates/grimble/src/**", "crates/crunk-check/**", "crates/crunk-rules/**", "crates/grimble-check/**", "packs/**"]

[[links]]
kind = "blocked-by"
target = "01MAPTA4MWR4FGHJ2TD5D7YEEB"

[[acceptance]]
text = "`--dry-run` prints new, changed and removed rules with the findings that start and stop, first place each"
bound = false

[[acceptance]]
text = "An update after which findings stop is written only with a yes for `pack:NAME`"
bound = false

[[acceptance]]
text = "The command opens no connection"
bound = false

[[acceptance]]
text = "No file of a pack exists twice in the repository, and `cargo package` of every crate holds what it reads"
bound = false

[[acceptance]]
text = "`[packs.websec]` without `from` switches a shipped pack on. Only `web` needs no table: it is on wherever crunk is set up, whichever program runs it"
bound = false
+++

The command copies a pack from a folder on disk, shows what starts and what stops, and writes the pin. Shipped packs lie once, in `crates/gob-packs/shipped/NAME/`, and are called `web`, `websec`, `sysdesign`, `unity`. `std`, `core-effects` and `crunk-core` become part of the program and are no packs any more. 9SMH9AS (a file of a pack read from outside its crate) ends with it.

Words: pack update.

Decided in D57 (docs/design/shared/open-points-2026-12/03-language.md#d57). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key L15.

no-story: the story behind it is the decision page; this ticket builds one part of it.
