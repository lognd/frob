+++
id = "01MAPTA7GDV9GJSSM6GEF314ME"
title = "Each rule says what it does when it cannot judge: it stops, it is owed, or it is counted"
type = "story"
category = "todo"
priority = "medium"
points = 8
parent = "01MAGAR7A1NF1GRHTX78MNW08H"
reporter = "lognd"
created = "2026-12-25T14:40:08Z"
updated = "2026-12-25T14:40:08Z"
idempotency_key = "open-2026-12-L25"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/gob-rules/**", "crates/gob-check/**", "crates/gob-plan/**", "crates/grimble-check/**", "crates/grimble-lints/**", "crates/crunk-rules/**", "frob.toml", "packs/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT9662FNWWQSKVB2GE981V"

[[links]]
kind = "blocked-by"
target = "01MAPT9A1WG87WRRS3AWD6A4FA"

[[links]]
kind = "blocked-by"
target = "01MAPT9K8Z2Z8ZDQ20HVMJ8Y1K"

[[acceptance]]
text = "The table of D65 is a test: every shipped rule stands on one side, and a rule without `cannot_tell = Stops | Owed | Counts` does not compile"
bound = false

[[acceptance]]
text = "What stops is a finding: `check` ends with exit 1, a new one stops the ticket that brings it, `baseline adopt` can take old ones over"
bound = false

[[acceptance]]
text = "It stands once, at its cause, under the name of the cause, however many rules wait for it; if a stopping and a counting rule wait, it stops"
bound = false

[[acceptance]]
text = 'What is counted is `not_judged=` in the last line, and `check --ticket` prints "not judged on your lines"; an old error that becomes undecided still counts as that error'
bound = false

[[acceptance]]
text = "A rule with a `lang` line is not asked about other languages; a language that nothing reads is one `no-detector` for each node, or one line without a model"
bound = false

[[acceptance]]
text = "A check that did not run is no finding: two tries, then `not_run=NAME`. With such a name in the run of the base or of the ticket there is no mark and no release"
bound = false

[[acceptance]]
text = "TICK007 is asked once at the landing, TICK011 runs in the slow lane; REL004, DRIFT006 and PM040 no longer use Unresolved as a mild warning"
bound = false

[[acceptance]]
text = "The slow lane divides, for each rule, the places not judged by the places looked at, and uploads the list of all rules with their share; more than 1 in 10 for one rule opens a repair ticket that names the five most frequent causes. COH002 gets its first repair here: one row for the methods of `Vec` and `String`"
bound = false

[[acceptance]]
text = "`required`, `must_measure`, `[check] fail_on_unresolved`, `[grimble] unknowns`, `[compute]` and the 1,982 names of `callee_trivial` are gone"
bound = false

[[acceptance]]
text = "In the example files of the rules `expect=unresolved` is called `expect=cannot_tell`: the rule could not judge this place, whichever side it is on"
bound = false

[[acceptance]]
text = "A repair ticket of the slow lane holds up no release"
bound = false
+++

In the newest full run 454 of 456 Unresolved passed, and nobody can read on the page of a rule what its silence means. Then every rule of the program names its side in its head, and in a rule file `report` stops unless the last line says `cannot_tell only counts because "..."`.

Words: cannot_tell.

Rules: COH002 REL004 DRIFT006 TICK007 TICK011.

Takes away: `[check] fail_on_unresolved`, `[coh] callee_trivial`, `[compute] dynamic_calls, effects, expansion_steps, normalization, notebook_order, public_signatures`.

Decided in D65 (docs/design/shared/open-points-2026-12/03-language.md#d65). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key L25.

no-story: the story behind it is the decision page; this ticket builds one part of it.
