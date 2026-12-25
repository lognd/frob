+++
id = "01MANM521RNKP7PGDF2HP0P1YH"
title = "`explain` prints a rule from its declaration; the 313 copied pages go"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01M4H0WWHV461NXWVCCNKAH3YP"
reporter = "lognd"
created = "2026-12-25T03:33:13Z"
updated = "2026-12-25T03:33:13Z"
idempotency_key = "pages-2026-12-PN14"
labels = ["no-story"]
scope = ["crates/gob-cli/**", "crates/gob-rules/**", "crates/gob-dev/**", "crates/gob-product/**", "crates/frob/**", "crates/grimble/**", "crates/*/src/**", "crates/*/tests/mdtest/**", "docs/reference/rules/**"]

[[links]]
kind = "blocked-by"
target = "01MANM4QMKTSESMQNRHGB57GZF"

[[acceptance]]
text = "`frob explain FLOW006` prints the same text as docs/reference/rules/FLOW006.md, from the same function"
bound = false

[[acceptance]]
text = "Each of the 313 rules has its examples beside its declaration, and the page shows those"
bound = false

[[acceptance]]
text = "crates/*/embedded/docs/reference/rules is gone: 313 files, 888 kB"
bound = false

[[acceptance]]
text = "The first build after a new rule needs no generated page"
bound = false

[[acceptance]]
text = "The packages for crates.io still build in CI"
bound = false
+++

The text of each rule is compiled into the program twice: once with its declaration (`doc`, crates/gob-rules/src/decl.rs:95), once as a copy of the generated page (`rule_pages!`, crates/gob-cli/src/explain.rs:33). Two things come first. The function that builds the page moves from gob-dev to a library that both use. And the examples get one place: for 140 of the 313 copied pages the generator takes them from crates/*/tests/mdtest/ID.md (crates/gob-dev/src/render/rules.rs:165). 101 of those rules have examples beside their declaration too, 39 have none there. When this lands, close VRXKEBH, and 8E4NFRH if it is still open. Decision text with a snippet: docs/design/shared/pages-2026-12/README.md (PG6).

Plan: docs/design/shared/pages-2026-12/README.md, key PN14. The file tickets.json beside it names the ticket behind each key.
No story: upkeep of this repository's own pages and checks.
