+++
id = "01MAPTB125AD2BH2RD8FCSX8XS"
title = '`status --view law`: what the laws ask and where it stands, without the word "compliant"'
type = "story"
category = "todo"
priority = "medium"
points = 3
parent = "01MAFWTG0Z0TQGK3SN8VW9HXGT"
reporter = "lognd"
created = "2026-12-25T14:40:35Z"
updated = "2026-12-25T14:40:35Z"
idempotency_key = "open-2026-12-L23"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/grimble/src/status_cmd.rs", "crates/frob/src/status_cmd.rs", "crates/crunk/src/status.rs", "crates/gob-diagnostics/**"]

[[links]]
kind = "blocked-by"
target = "01MAPTAZRCFSEW9KM9AGGB94G1"

[[acceptance]]
text = "`status --view law` prints the five words of D60 and never counts zero places as `passed`; an exception never turns `failed` into `passed`"
bound = false

[[acceptance]]
text = "`cannot tell` is no finding and stops no landing; a text that still needs its yes is owed; a duty before its first day is listed with the days left"
bound = false

[[acceptance]]
text = "A row that asks a program which is not set up is `untested`, and the line names the command, for example `crunk init`"
bound = false

[[acceptance]]
text = 'One test over all texts of the three programs finds no "compliant", "conformant" or "certified"'
bound = false
+++

One report over both halves: grimble answers for the code and the model, crunk for the screen, frob prints both.

Decided in D60 (docs/design/shared/open-points-2026-12/03-language.md#d60). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key L23.

no-story: the story behind it is the decision page; this ticket builds one part of it.
