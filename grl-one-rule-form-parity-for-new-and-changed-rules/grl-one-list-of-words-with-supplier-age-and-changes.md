+++
id = "01MAPT9ANGDGS7GXNDSB9QNN5K"
title = "GRL: one list of words, with supplier, age and changes"
type = "story"
category = "todo"
priority = "high"
points = 8
parent = "01MAFWTG0Z0TQGK3SN8VW9HXGT"
reporter = "lognd"
created = "2026-12-25T14:39:39Z"
updated = "2026-12-25T14:39:39Z"
idempotency_key = "open-2026-12-L04"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/gob-plan/**", "crates/gob-ir/src/registry.rs", "crates/gob-dev/src/vocab.rs", "crates/gob-dev/src/render/**", "crates/grimble-model/src/keywords.rs", "docs/reference/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT9A1WG87WRRS3AWD6A4FA"

[[acceptance]]
text = "Every rule file starts with `catalog N`; a file without it runs nothing and says so; with a used word that is gone or changed after N it is GRL028 as printed in D51, and only the rules that use such a word do not run. Of a file with a higher number nothing is read"
bound = false

[[acceptance]]
text = "A row has `word`, `by`, `says`, `since`, and where needed `changed`, `reworded`, `replaces`, `guesses`; a field that may be missing is marked, on the reference page with a `?`"
bound = false

[[acceptance]]
text = "The release writes a copy of the list; a test compares with it: another type or another text without `changed` is red, and the number rises with the first change after a release"
bound = false

[[acceptance]]
text = "A test fails when a word of the model is neither in the list nor marked `not for rules, because ...`"
bound = false

[[acceptance]]
text = "An old word and a guess are answered with the right one and never accepted; high volume, bursty, hot, tier-1, zero-trust and priority are answered `no fact`"
bound = false

[[acceptance]]
text = "A new word needs two rules that ask for it, a supplier, `since` and three examples; a word that no program supplies cannot be used"
bound = false
+++

`words.toml` is the source for the parser, `explain`, the reference pages and the help of the messages. It takes over what is left of 53R1R5B (claims, boundaries, actors, steps, pages, entities), MKPGQP2 (form, meaning, old words, guesses) and YMH3XW7 (`explain` prints a row).

Words: catalog, by, since, changed, replaces, guesses.

Rules: GRL028.

Decided in D51, D13 (docs/design/shared/open-points-2026-12/03-language.md#d51; docs/design/grimble/review-2026-12/01-decisions.md#d13). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key L04.

no-story: the story behind it is the decision page; this ticket builds one part of it.
