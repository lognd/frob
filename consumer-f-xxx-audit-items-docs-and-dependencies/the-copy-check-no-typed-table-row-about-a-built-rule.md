+++
id = "01MANM51EN0BSBN04R0W9Y6AKV"
title = "The copy check: no typed table row about a built rule"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01M4H0WWHV461NXWVCCNKAH3YP"
reporter = "lognd"
created = "2026-12-25T03:33:13Z"
updated = "2026-12-25T03:33:13Z"
idempotency_key = "pages-2026-12-PN13"
labels = ["no-story"]
scope = ["crates/frob/tests/siblings/**", "docs/design/grimble/**"]

[[links]]
kind = "blocked-by"
target = "01MANM50TF83X91YAG6BVD1ERV"

[[acceptance]]
text = "Given a typed table row that starts with the name of a built rule, outside a printed block, then the check names it and the block that prints it"
bound = false

[[acceptance]]
text = "The four pages have none left: a printed block, or a sentence that gives the reason and links to the rule's page"
bound = false

[[acceptance]]
text = "The other rows stand in a list that can only shrink"
bound = false
+++

393 such rows stand on 38 of the pages that stay. 163 of them are on four pages: grmb-rules.md 83, LANGUAGE.md 34, language-v2.md 25, rule-families-ci.md 21. Decision text with a snippet: docs/design/shared/pages-2026-12/README.md (PG4).

Plan: docs/design/shared/pages-2026-12/README.md, key PN13. The file tickets.json beside it names the ticket behind each key.
No story: upkeep of this repository's own pages and checks.
