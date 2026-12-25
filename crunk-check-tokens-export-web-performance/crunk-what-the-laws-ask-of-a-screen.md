+++
id = "01MAPTB0DY6QJ9Y73JG615ND82"
title = "crunk: what the laws ask of a screen"
type = "story"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2PT9FREMZ9KWERVWS4T09B"
reporter = "lognd"
created = "2026-12-25T14:40:34Z"
updated = "2026-12-25T14:40:34Z"
idempotency_key = "open-2026-12-L19"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/crunk-rules/**", "crates/crunk-check/**", "crates/crunk-spec/**", "packs/crunk-web/**"]

[[links]]
kind = "blocked-by"
target = "01MAPTAW45EE37SNQN87RB8AAE"

[[links]]
kind = "blocked-by"
target = "01MAPTAZRCFSEW9KM9AGGB94G1"

[[acceptance]]
text = "The law's own printed words pass; other words are `cannot tell` until `approve law:ID@LANG`; one more word on the control or in its spoken name makes it unequal"
bound = false

[[acceptance]]
text = "A layer of a consent banner where one can say yes and not no is CONSENT004; an optional consent that is ticked is CONSENT005; a paid extra that is ticked is TRUST002"
bound = false

[[acceptance]]
text = "The yes holds for this text, this language and this row; a changed text asks again"
bound = false

[[acceptance]]
text = "Where nothing carries `data-satisfies` or stands under `satisfies` the four rules say nothing"
bound = false

[[acceptance]]
text = "TRUST003 reads the record of `tryControls`; without it the rule is owed"
bound = false

[[acceptance]]
text = "`eu.consent_back` (the yes can be taken back as easily as it was given) is `cannot tell` until `approve law:eu.consent_back@LANG`"
bound = false

[[acceptance]]
text = "The message of LAW001 prints the line in the right form when somebody has written the duty on the left"
bound = false
+++

`data-satisfies="law.ID"` on a control answers a duty that asks crunk. Where the control is not our HTML the page file answers in the view: `satisfies = { buy = "law.eu.order_button" }`. The ready checks CONSENT004, CONSENT005, TRUST002 and TRUST003 judge only what carries it.

Words: data-satisfies.

Rules: CONSENT004 CONSENT005 TRUST002 TRUST003.

Decided in D60, CK9 (docs/design/shared/open-points-2026-12/03-language.md#d60; docs/design/shared/open-points-2026-12/01-crunk.md#ck9). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key L19.

no-story: the story behind it is the decision page; this ticket builds one part of it.
