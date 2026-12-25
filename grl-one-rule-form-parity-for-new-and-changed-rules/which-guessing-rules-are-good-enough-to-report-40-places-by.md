+++
id = "01MAPTAS11YAQZH8Q281XEQP1F"
title = "Which guessing rules are good enough to report: 40 places by lot"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAFWTG0Z0TQGK3SN8VW9HXGT"
reporter = "lognd"
created = "2026-12-25T14:40:26Z"
updated = "2026-12-25T14:40:26Z"
idempotency_key = "open-2026-12-L21"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/gob-rules/src/precision.rs", "crates/gob-rules/src/precision_history.rs", "crates/gob-check/src/precision_history.rs", "docs/design/shared/rules.md"]

[[links]]
kind = "blocked-by"
target = "01MAPTAAR9D9JT9JT1WFQA655T"

[[acceptance]]
text = "The draw is the same for everybody who names the same commit"
bound = false

[[acceptance]]
text = "`judged.toml` holds the 40 places, who judged them and how many were wrong; the page of the rule and `explain` print it"
bound = false

[[acceptance]]
text = "The table in `rules.md` prints for 0 to 4 wrong ones how bad the rule can still be"
bound = false

[[acceptance]]
text = "A rule changed after its judgement counts as not judged"
bound = false

[[acceptance]]
text = 'Every shipped rule that rests on a likeness, a shape or a number nobody here chose is marked "not judged yet"; COH001 is judged in this ticket'
bound = false

[[acceptance]]
text = "A rule of a pack whose 40 places stand in `judged.toml` with at most 2 wrong may say `report`; without them that is PACK005"
bound = false
+++

The rule of small point 9: 40 places drawn at random, before exceptions and baseline, at most 2 wrong. The program draws and prints the places, a person or an agent judges them, and the result is kept in `judged.toml` beside the rule.

Words: judged.toml.

Takes away: `frob rule dismiss`, `[check] not_useful_ceiling`.

Decided in D54 (docs/design/shared/open-points-2026-12/03-language.md#d54). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key L21.

no-story: the story behind it is the decision page; this ticket builds one part of it.
