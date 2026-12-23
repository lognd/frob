+++
id = "01M9Q0TZZ37KKAN3GA8G46XB70"
title = "crunk TW006 (tailwind collision) is emitted but has no rule page and crunk explain TW006 fails, unlike TW001-TW005"
type = "bug"
category = "todo"
priority = "medium"
points = 2
parent = "01MA2PT9FREMZ9KWERVWS4T09B"
reporter = "lognd"
created = "2026-12-13T06:18:28Z"
updated = "2026-12-23T08:45:44Z"

[[acceptance]]
text = "crunk explain TW006 and frob explain GATE001 print a rule page; a test lists every emitted rule id against docs/reference/rules"
bound = false
+++

Repro: cd into a crunk project; 'crunk explain TW006' -> E-USAGE 'no rule with the id TW006'. COLLISION_RULE = "TW006" in crates/crunk-ingest/src/tailwind/collisions.rs; docs/reference/rules has TW001-TW005 only and docs/guides/crunk.md mentions only data.collisions. Existing ticket S4H0Q9 covers pack rules (SEC1xx, GALLERY*...) but not TW006, MDT001/MDT002 or GATE001, which are also emitted yet have neither a page nor an explain entry (frob explain GATE001 -> 'no rule GATE001').
