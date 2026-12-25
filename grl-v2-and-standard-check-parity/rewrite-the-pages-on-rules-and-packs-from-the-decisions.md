+++
id = "01MAPT8V1Y5B6Z6V5WXN1TZ5F3"
title = "Rewrite the pages on rules and packs from the decisions"
type = "docs"
category = "todo"
priority = "high"
points = 5
parent = "01MAFWTG0Z0TQGK3SN8VW9HXGT"
reporter = "lognd"
created = "2026-12-25T14:39:23Z"
updated = "2026-12-25T14:40:45Z"
idempotency_key = "open-2026-12-L20"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["docs/design/grimble/**", "docs/design/shared/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT8PBAGJBZ1NB17R2Z5V4R"

[[acceptance]]
text = "No ```grl block under docs/design/ has a form that is GRL019, and each one is read by the parser once L02 (~BG2FRTQ) has landed"
bound = false

[[acceptance]]
text = 'The table "What this changes in decisions that exist" of page 03 is worked off line by line'
bound = false

[[acceptance]]
text = "The new page is shorter than the pages it replaces, and those are deleted with the reasons that are still needed moved over"
bound = false

[[acceptance]]
text = "`capabilities.md` no longer has `may until=`, and `boundaries.md` shows the approval as `boundary:NAME`"
bound = false

[[acceptance]]
text = "The part on yes and no in `design-guarantees.md` has the table of D61: which way is looser for each clause"
bound = false
+++

`grl-v2/*` and `grl-spec.md` become one page with 07-rule-language.md as its core. `packs-and-plugins.md` sections 4 to 8 and 10 to 12, `rules.md` 6.1.4 and the levels in `capabilities.md` follow; `boundaries.md` 4 gets the three additions of D55; the pages that infer an owner go; `design-guarantees.md` and `l9-l12.md` get the yes of D61. What "cannot tell" does (D65) takes the place of `required` in LANGUAGE.md, rules.md and capabilities.md. The rule texts of D13, D15 and D17, the rule part of the cheat sheet and `04-worked-example.grl.txt` get the new form. Paper only, so it comes first. What is left of XHP31H9 and KB68QEB is this.

Decided in D49, D51, D56, D57, D58, D61 to D65 (docs/design/shared/open-points-2026-12/03-language.md#d49, #d51, #d56, #d57, #d58, #d61 to #d65). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key L20.

no-story: the story behind it is the decision page; this ticket builds one part of it.
