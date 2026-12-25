+++
id = "01MAPSFX2SJAZ5PNH71EMHEPPQ"
title = "A baseline table for DOC003, DOC006 or DOC007 has no name that both frob and grimble accept"
type = "bug"
category = "todo"
priority = "high"
points = 3
parent = "01MA2PTAHW0363AQKY03V5KGCK"
reporter = "lognd"
created = "2026-12-25T14:25:46Z"
updated = "2026-12-25T14:25:46Z"
idempotency_key = "friction-2026-12-25-docowner"
labels = ["no-story"]
scope = ["crates/gob-rules/src/**", "crates/frob-check/**", "crates/grimble-check/src/product.rs"]

[[acceptance]]
text = "Every rule that `frob explain` calls a rule of frob is accepted under `[frob.RULE]`; a test goes through all of them, and one does the same for grimble and crunk"
bound = false

[[acceptance]]
text = "A table under the wrong program is refused by `frob check` itself, with the right name, before a sibling starts"
bound = false

[[acceptance]]
text = "The message names `frob-baseline.toml`, not `grimble.toml`"
bound = false

[[acceptance]]
text = "`grimble check` alone mutes what `[grimble.RULE]` lists: a baselined DUP002 finding is not reported"
bound = false
+++

`frob explain DOC003` says the rule belongs to frob. `[frob.DOC003]` in `frob-baseline.toml` is refused by `frob check` ("names a rule `frob` does not have"). `[grimble.DOC003]` is accepted there, but then grimble stops with exit 3, which frob reports as SIB001, a failed sibling, so no finding of grimble is judged at all. `[frob.PM007]` works. frob asks its global list of rules (`crates/frob-check/src/snapshot.rs`, `check_known`), and that list seems to lack the rules of `frob-obligations`.

From the notes of a repository that uses frob 0.533.12 and grimble on Windows (25 December 2026).

no-story: a repair, it needs no story.
