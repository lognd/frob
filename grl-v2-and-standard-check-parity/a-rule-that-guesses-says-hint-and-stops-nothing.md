+++
id = "01MAPTAAR9D9JT9JT1WFQA655T"
title = "A rule that guesses says `hint` and stops nothing"
type = "story"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTG0Z0TQGK3SN8VW9HXGT"
reporter = "lognd"
created = "2026-12-25T14:40:12Z"
updated = "2026-12-25T14:40:12Z"
idempotency_key = "open-2026-12-L06"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/gob-plan/**", "crates/gob-rules/**", "crates/gob-ir/src/vocab/**", "crates/grimble-check/**", "crates/frob-check/src/hints.rs", "crates/gob-product/src/next_cmd.rs", "packs/**"]

[[links]]
kind = "blocked-by"
target = "01MAPTA3Z251ASGVCMYYBCD8HT"

[[links]]
kind = "blocked-by"
target = "01MAPTAA29EW9E6TASSKZ89MH0"

[[acceptance]]
text = "A hint is one line per rule in `frob next` with the number of places; it has no exit code and is never Unresolved"
bound = false

[[acceptance]]
text = "In a pack, `report` that rests on a pattern over a name, over code text or on the bare name of a call is PACK005; text that is itself the subject is fine"
bound = false

[[acceptance]]
text = "`[rules.ID] quiet_below = N` with `because` keeps it quiet as long as it has fewer than N places; `next` prints that line with the doubled number, and nobody has to agree to it"
bound = false

[[acceptance]]
text = "`severity`, `nature` and `waivable_by` are gone from rules, packs, pages and JSON; PII101, PII102, PII103, COMPLY101 (as PII104) and GRL105 are hints; a question that no fact answers is one too"
bound = false

[[acceptance]]
text = "With frob absent `grimble next` prints the same lines"
bound = false

[[acceptance]]
text = "TIME003 is a hint too (a fixed date beside a clock)"
bound = false
+++

`hint` stands where `report` would stand. The loader decides what a guess is. COH004, NEAT031, DUP002, DUP004 to DUP006 and the convention items of LAUNCH change in the same step; COH001 to COH003 and DUP001 prove what they say and stay. STORE, SQL and ROUTE rules that match bare names change with L07 (~YBCD8HT) and L08 (~KZ89MH0).

Words: hint, quiet_below.

Rules: PACK005.

Takes away: `grimble next` `--ci`.

Decided in D54 (docs/design/shared/open-points-2026-12/03-language.md#d54). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key L06.

no-story: the story behind it is the decision page; this ticket builds one part of it.
