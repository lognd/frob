+++
id = "01MANM4YCYM1TB6DTGD9JMXJVP"
title = "DOC007: a page that nothing needs is an error"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01M4H0WWHV461NXWVCCNKAH3YP"
reporter = "lognd"
created = "2026-12-25T03:33:09Z"
updated = "2026-12-25T03:33:09Z"
idempotency_key = "pages-2026-12-PN08"
labels = ["no-story"]
scope = ["crates/frob-obligations/**", "crates/frob-doc/**", "crates/gob-dev/**", "crates/gob-config/**", "docs/design/pages.toml", "docs/reference/rules/**"]

[[links]]
kind = "blocked-by"
target = "01MANM4S3SCTH92VYRT0NHCK03"

[[acceptance]]
text = "Given a page that only other pages, the index or a changelog entry name, when `frob check` runs, then DOC007 names the page, its size in words and how many pages link to it"
bound = false

[[acceptance]]
text = "Given one line in a code comment, a setting, a model file, a front page or an open ticket names it, then it is silent; what is compiled into a program counts as named"
bound = false

[[acceptance]]
text = "Given only a generated file, a copy, a register or a list of names (docs_rule_ids.allow) names it, then it fires"
bound = false

[[acceptance]]
text = "Given the ledger cannot be read, then a page that only a ticket could save is Unresolved, not an error"
bound = false

[[acceptance]]
text = "`[docs] front` lists the front pages; the default is the markdown files of the root folder without the changelogs"
bound = false

[[acceptance]]
text = "docs/design/pages.toml, `cargo dev pages` and WORK020 are gone"
bound = false

[[acceptance]]
text = "The pages that fail today stand in a list that can only shrink"
bound = false
+++

Today DOC007 follows links from an index that lists every page, so in this repository it can hardly fire. New question: does a model item, code, a setting, a front page or an open ticket name the page? "Name" means the path from the root, or the file name when only one page has it. When this lands, close B8YH8ND and TMEBGBG (`close_later`). The owner agreed on 24 December 2026 that the register and the hand-written indexes go (question 6); the indexes go with PN15. Decision text with a snippet: docs/design/shared/pages-2026-12/README.md (PG1).

Plan: docs/design/shared/pages-2026-12/README.md, key PN08. The file tickets.json beside it names the ticket behind each key.
No story: upkeep of this repository's own pages and checks.
