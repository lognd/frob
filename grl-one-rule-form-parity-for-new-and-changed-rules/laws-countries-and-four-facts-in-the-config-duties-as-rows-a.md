+++
id = "01MAPTAZRCFSEW9KM9AGGB94G1"
title = 'Laws: countries and four facts in the config, duties as rows, a report that never says "compliant"'
type = "story"
category = "todo"
priority = "medium"
points = 8
parent = "01MAFWTG0Z0TQGK3SN8VW9HXGT"
reporter = "lognd"
created = "2026-12-25T14:40:33Z"
updated = "2026-12-25T14:41:04Z"
idempotency_key = "open-2026-12-L18"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/gob-config/**", "crates/gob-packs/**", "crates/grimble-bind/**", "crates/grimble-check/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT9SAG0JTP30VANRGEMTAR"

[[links]]
kind = "blocked-by"
target = "01MAPTA3Z251ASGVCMYYBCD8HT"

[[links]]
kind = "blocked-by"
target = "01MAPTA4MWR4FGHJ2TD5D7YEEB"

[[acceptance]]
text = "A row without `source`, `url` or `read` does not load; a row nobody has read again for 12 months is an Error in the slow lane of this repository; a row before its first day is listed with the days left and stops nothing"
bound = false

[[acceptance]]
text = "The first page (a page file, or an `Entry` of kind `ui`) makes a missing `[market]` one CFG002; `countries = []` with a reason ends it; a repository without pages is never asked; a country without rows of its own prints `cannot tell`, also a member state that has only the EU's"
bound = false

[[acceptance]]
text = "A duty without an answer is LAW001, printed by each program for its half, and stops only the change that brings it; `sorry` in `[market]` lets work land and stops a release"
bound = false

[[acceptance]]
text = "An answer that takes duties away, and the first table, need a reason and a yes; `micro_company` also needs `until`, at most a year ahead"
bound = false

[[acceptance]]
text = "A model that loads statistics before the yes is ORD001 and `failed` for `eu.consent_first`; without any claim the row is LAW001; an exception does not make it `passed` (fixture)"
bound = false

[[acceptance]]
text = "The duty `eu.provider` counts for every page that somebody outside can open, also one without a sale"
bound = false
+++

`[market]` in the config file, the list of duties with source and the day it was read, `satisfies law.ID` in the model, and LAW001. The first 19 rows stand in D60. B0QHQEG becomes this ticket; 9WT0FJ7 becomes the next one. (COMPLY101 becomes the hint PII104 in L06 (~FQA655T).) The report is L23 (~FCSX8XS).

Words: market, duty, satisfies, law.

Rules: LAW001 CFG002 PII104.

Decided in D60 (docs/design/shared/open-points-2026-12/03-language.md#d60). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key L18.

no-story: the story behind it is the decision page; this ticket builds one part of it.
