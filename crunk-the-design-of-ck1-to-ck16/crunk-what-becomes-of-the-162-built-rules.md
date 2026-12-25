+++
id = "01MAPTB3MWACM4M5BNNXS0PBK4"
title = "crunk: what becomes of the 162 built rules"
type = "story"
category = "todo"
priority = "medium"
points = 8
parent = "01MA2PT9FREMZ9KWERVWS4T09B"
reporter = "lognd"
created = "2026-12-25T14:40:37Z"
updated = "2026-12-25T14:40:37Z"
idempotency_key = "open-2026-12-C20"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/crunk-rules/**", "crates/crunk-gallery/**", "docs/reference/rules/**", "tests/crunk-parity/**"]

[[links]]
kind = "blocked-by"
target = "01MAPTAYF7YYDNC8ZS1TT8H9ZD"

[[links]]
kind = "blocked-by"
target = "01MAPTB30MZZZCE1PWA2NJJ9RN"

[[acceptance]]
text = "Every row of section 3 is done; a test compares the list of rules in the program with the table"
bound = false

[[acceptance]]
text = "The families SLOP, CRAFT, HUMAN, UX, VIS and GALLERY are gone, with their pages and fixtures"
bound = false

[[acceptance]]
text = "The parity corpus holds only rules that exist"
bound = false

[[acceptance]]
text = "Each replayed step of the end-to-end tests names the rule it expects; another rule that fires makes it fail"
bound = false

[[acceptance]]
text = "ORG005 is part of ORG001"
bound = false

[[acceptance]]
text = "The families that only count (WEBPERF101 to 108, SEO101 to 103, STORE101, STORE103) have one number per rule; ROUTE108, ROUTE109 and SQL108 are grimble's"
bound = false
+++

02-crunk-rules.md, section 3: 24 stay, 48 get a new sentence, 29 join another rule, 25 become part of a question, 36 go. A rule goes in the change that brings what takes its place, so this ticket does only what no other one did.

Decided in CK9 (docs/design/shared/open-points-2026-12/01-crunk.md#ck9). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key C20.

no-story: the story behind it is the decision page; this ticket builds one part of it.
