+++
id = "01MAPT9A1WG87WRRS3AWD6A4FA"
title = "GRL: every shipped rule file in the one form; the old reader goes"
type = "task"
category = "todo"
priority = "high"
points = 5
parent = "01MAFWTG0Z0TQGK3SN8VW9HXGT"
reporter = "lognd"
created = "2026-12-25T14:39:38Z"
updated = "2026-12-25T14:40:51Z"
idempotency_key = "open-2026-12-L22"
labels = ["no-story", "design:open-points-2026-12", "creates:docs/design/shared/open-points-2026-12/**"]
scope = ["packs/**", "crates/*/embedded/packs/**", "crates/gob-plan/**", "crates/gob-mdtest/**", "docs/design/shared/open-points-2026-12/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT98SBTT3KWSEWXBG2FRTQ"

[[acceptance]]
text = "Each converted rule finds the same places on the fixtures and on this repository as before; a difference is listed in the ticket with its reason"
bound = false

[[acceptance]]
text = "No rule in the old form is left in the repository; an old word is GRL019 with the line to write"
bound = false

[[acceptance]]
text = "SCOPE001 goes with F37 (~6F25WV2), GRL101 becomes GRL011 and GRL020, as do GRL102 and GRL104; none of the four is converted"
bound = false

[[acceptance]]
text = 'The gate that asks each rule for examples (`gob-mdtest`) asks for one that fires and one that is clean, and for `cannot_tell` only where the text has `cannot_tell when` or the Rust code makes one; the rows `kind = "unresolved"` of its allowlist go'
bound = false

[[acceptance]]
text = "`grimble fmt` writes the new form and leaves a converted file as it is"
bound = false
+++

Of the 70 shipped rule files four go (SCOPE001, GRL101, GRL102, GRL104); the other 66, their examples and tests are converted, the programs read rules with the reader of L02 (~BG2FRTQ), and the old one is deleted. `09-converted-rules.grl.txt` in the folder of the plan holds the files as the trial converted them: each was read with exactly one meaning, but none has run on its fixtures yet. This ticket splits it up and deletes it.

Takes away: `grimble rule fmt`.

Decided in D49 (docs/design/shared/open-points-2026-12/03-language.md#d49). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key L22.

no-story: the story behind it is the decision page; this ticket builds one part of it.
