+++
id = "01MAPTAW45EE37SNQN87RB8AAE"
title = "crunk: `tryControls`, and the eight rules that need it"
type = "story"
category = "todo"
priority = "medium"
points = 8
parent = "01MA2PT9FREMZ9KWERVWS4T09B"
reporter = "lognd"
created = "2026-12-25T14:40:30Z"
updated = "2026-12-25T14:41:04Z"
idempotency_key = "open-2026-12-C10"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/crunk-check/**", "crates/crunk-rules/**", "crates/crunk/src/init/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT9DVE0SJ39F0A00NJDCMP"

[[links]]
kind = "blocked-by"
target = "01MAPTAC1XZD8EC9HXAV12GDGP"

[[acceptance]]
text = "Each rule has a page that breaks it and one that does not, both run in a real browser in the slow lane of this repository"
bound = false

[[acceptance]]
text = "Without the record the rules are owed, never clean; on a device with `html = false` they are not asked"
bound = false

[[acceptance]]
text = "The exemptions of the table in 02-crunk-rules.md have a fixture each"
bound = false
+++

The second function of the helper goes through a page with keyboard and mouse once and writes down what it finds. Eight rules read that record here, A11Y131 to A11Y135 and A11Y137 to A11Y139; the ninth, TRUST003, comes with L19 (~615ND82).

Words: tryControls.

Rules: A11Y131 A11Y132 A11Y133 A11Y134 A11Y135 A11Y137 A11Y138 A11Y139.

Decided in CK2, CK16 (docs/design/shared/open-points-2026-12/01-crunk.md#ck2, #ck16). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key C10.

no-story: the story behind it is the decision page; this ticket builds one part of it.
