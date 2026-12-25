+++
id = "01MAPTAYF7YYDNC8ZS1TT8H9ZD"
title = "crunk: the new rules that read a drawing or the shots"
type = "story"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2PT9FREMZ9KWERVWS4T09B"
reporter = "lognd"
created = "2026-12-25T14:40:32Z"
updated = "2026-12-25T14:40:32Z"
idempotency_key = "open-2026-12-C19"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/crunk-rules/**", "crates/crunk-check/**", "crates/crunk/src/init/**"]

[[links]]
kind = "blocked-by"
target = "01MAPTAC1XZD8EC9HXAV12GDGP"

[[links]]
kind = "blocked-by"
target = "01MAPTAEK6ZRJZE27S0AC37SN4"

[[links]]
kind = "blocked-by"
target = "01MAPTAG079W13BVBG0FJTQMBH"

[[links]]
kind = "blocked-by"
target = "01MAPTAGTAC5HNNXJM25JJ0HS9"

[[acceptance]]
text = "Each rule has a page, a fixture that fires, one that stays silent, and one for each exemption of its row"
bound = false

[[acceptance]]
text = "The page at 320 px and the wide letter spacing are measured by the helper, without a picture"
bound = false

[[acceptance]]
text = "What a rule finds after a landing is one repair ticket per change"
bound = false
+++

The rows of 02-crunk-rules.md, section 2, whose need is `layout` or `running` and that no other ticket names, and the half that reads the running page of A11Y122, I18N008, LINK004, RESP003, SEO121, SEO122 and VIEW001 (a view that the last full run did not bring).

Rules: A11Y122 A11Y128 A11Y129 A11Y130 A11Y136 I18N008 LAYOUT006 LAYOUT007 LINK004 RESP003 SEO121 SEO122 VIEW001 WEBPERF109 WEBPERF110.

Decided in CK9, CK16 (docs/design/shared/open-points-2026-12/01-crunk.md#ck9, #ck16). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key C19.

no-story: the story behind it is the decision page; this ticket builds one part of it.
