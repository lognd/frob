+++
id = "01MANM507T7YPNC9EMS87NBWGN"
title = "Sort what counts as planned: an open ticket, or off the page"
type = "docs"
category = "todo"
priority = "medium"
points = 3
parent = "01M4H0WWHV461NXWVCCNKAH3YP"
reporter = "lognd"
created = "2026-12-25T03:33:11Z"
updated = "2026-12-25T03:33:11Z"
idempotency_key = "pages-2026-12-PN11"
labels = ["no-story"]
scope = ["docs/design/**", "crates/frob/tests/siblings/**"]

[[links]]
kind = "blocked-by"
target = "01MANM4ZMH7BNYKN00MRNBB30B"

[[acceptance]]
text = "For each name: an open ticket names it and `(planned)` stands on the page, or it is off the page"
bound = false

[[acceptance]]
text = "docs_rule_ids.allow has no row `planned` left, and the lists of PN10 are empty for commands and settings"
bound = false
+++

195 rule names count as planned. For 112 of them the noted ticket is closed, and no open ticket names 67 of them (`pages.planned_without_a_ticket`). Design pages use 63 commands that do not exist, in 180 places. How to decide: the page describes it as a part of the design -> an open ticket names it, the one of its family or a new one. It only stands in a list of ideas -> off the page. Neither is clear -> on a list for the coordinator, in the ticket. Decision text with a snippet: docs/design/shared/pages-2026-12/README.md (PG3).

Plan: docs/design/shared/pages-2026-12/README.md, key PN11. The file tickets.json beside it names the ticket behind each key.
No story: upkeep of this repository's own pages and checks.
