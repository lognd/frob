+++
id = "01MANM4QMKTSESMQNRHGB57GZF"
title = "Put the page plan of December 2026 into the repository"
type = "docs"
category = "todo"
priority = "medium"
points = 1
parent = "01M4H0WWHV461NXWVCCNKAH3YP"
reporter = "lognd"
created = "2026-12-25T03:33:03Z"
updated = "2026-12-25T10:05:15Z"
idempotency_key = "pages-2026-12-PN01"
labels = ["no-story"]
scope = ["docs/design/shared/pages-2026-12/**", "docs/design/README.md", "docs/design/pages.toml", "docs/README.md", "crates/frob/tests/siblings/docs_rule_ids.allow"]

[[acceptance]]
text = "docs/design/shared/pages-2026-12/ holds README.md and tickets.json"
bound = false

[[acceptance]]
text = "On dev-next the test `every_named_rule_id_exists_or_is_listed` passes, and `cargo dev gen docs-index --check` finds nothing to change"
bound = false
+++

**Ready to land:** the branch `design/grimble-review` holds docs/design/shared/pages-2026-12/ (one page, one ticket list), one line in docs/design/README.md and one entry in docs/design/pages.toml. The same branch repairs two checks that the two earlier proposals broke on dev-next: 22 rule names were in no list, and docs/README.md missed 15 pages. The folder goes when the last ticket of its list is closed.

Plan: docs/design/shared/pages-2026-12/README.md, key PN01. The file tickets.json beside it names the ticket behind each key.
No story: upkeep of this repository's own pages and checks.
