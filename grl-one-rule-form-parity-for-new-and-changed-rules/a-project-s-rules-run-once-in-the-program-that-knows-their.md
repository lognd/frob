+++
id = "01MAPTA5HNWHP5M4QYD5B25CD6"
title = "A project's rules run once, in the program that knows their words"
type = "story"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTG0Z0TQGK3SN8VW9HXGT"
reporter = "lognd"
created = "2026-12-25T14:40:06Z"
updated = "2026-12-25T14:40:06Z"
idempotency_key = "open-2026-12-L12"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/frob-check/src/grl.rs", "crates/frob-check/src/grl_rules.rs", "crates/grimble-check/src/project_rules.rs", "crates/crunk-check/**", "crates/crunk/src/**"]

[[links]]
kind = "blocked-by"
target = "01MAPTA4MWR4FGHJ2TD5D7YEEB"

[[acceptance]]
text = "frob starts grimble in every repository that has a file in a language grimble reads; without a model it runs the rules that need none. `frob init` writes the tables of the shipped packs that fit the files it finds; later `next` names a shipped pack that fits files here and has no table"
bound = false

[[acceptance]]
text = "Words of both programs in one rule are GRL108, and the message says how to split it; `Ticket`, `Lease` and `ChangedPath` go"
bound = false

[[acceptance]]
text = "An own rule that can never look at anything (no such thing here, a table without a row, a path or full name in quotes that no file and no row knows) is Unresolved, `vacuous`; one that looked and found nothing prints `checked 0 of 4,812 calls` and is clean"
bound = false

[[acceptance]]
text = "After 20 million steps what was found stands and the rest is one Unresolved, `budget`; the number of steps is the same on every machine"
bound = false

[[acceptance]]
text = "A rule file that does not load is GRL016 in every program, and its other rules run; an own rule in a family that the program owns is PACK004"
bound = false

[[acceptance]]
text = "Measured on a repository without a model: starting grimble for the rules adds at most 5 seconds; the number stands in the ticket"
bound = false

[[acceptance]]
text = "Where grimble does not check the repository, crunk starts the same runner with the pack `web`; never both"
bound = false

[[acceptance]]
text = "`crunk rule new` and `crunk rule test` do what grimble's do"
bound = false

[[acceptance]]
text = "A repository with rules and no grimble installed says `not_run=grimble`, never that the rules are clean"
bound = false

[[acceptance]]
text = "`grimble rule new` takes the next free number, and PACK004 lists the families that are taken"
bound = false
+++

`rules/*.grl` is read by grimble for code, files, model and design values, and by crunk for what a measured page shows. frob's own runner, the table `[grl]` and `rules/*.grl.toml` go.

Words: vacuous, budget.

Rules: GRL016 GRL108 PACK004.

Takes away: `frob rule check`, `frob rule fmt`, `frob rule new`, `frob rule test`.

Decided in D56 (docs/design/shared/open-points-2026-12/03-language.md#d56). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key L12.

no-story: the story behind it is the decision page; this ticket builds one part of it.
