+++
id = "01MANM53YJV01ZWW3N7CPF91BP"
title = "The typed page header goes, and a page that calls itself a proposal is decided or moved"
type = "docs"
category = "todo"
priority = "medium"
points = 5
parent = "01M4H0WWHV461NXWVCCNKAH3YP"
reporter = "lognd"
created = "2026-12-25T03:33:15Z"
updated = "2026-12-25T03:33:15Z"
idempotency_key = "pages-2026-12-PN15"
labels = ["no-story"]
scope = ["docs/**", "crates/frob-obligations/**", "crates/gob-symbols/src/docstatus.rs", "crates/gob-dev/src/render/docs_index.rs", "README.md"]

[[links]]
kind = "blocked-by"
target = "01MANM4R9PYYGRGBSWP7MPZHCB"

[[links]]
kind = "blocked-by"
target = "01MANM4SV87QQZW0BZKPCD35WG"

[[links]]
kind = "blocked-by"
target = "01MANM4W25PV20VG55SKK687GA"

[[links]]
kind = "blocked-by"
target = "01MANM4X9Z82J0F8AG3Q0NMM9H"

[[links]]
kind = "blocked-by"
target = "01MANM4YCYM1TB6DTGD9JMXJVP"

[[links]]
kind = "blocked-by"
target = "01MANM4Z1BVN60WJE8DVD1HRXM"

[[links]]
kind = "blocked-by"
target = "01MANM507T7YPNC9EMS87NBWGN"

[[links]]
kind = "blocked-by"
target = "01MANM51EN0BSBN04R0W9Y6AKV"

[[links]]
kind = "blocked-by"
target = "01MANM53A10ZE8PW71DFZAY2B0"

[[acceptance]]
text = "No written page has such a line; DOC003 reports one and its fix takes it out"
bound = false

[[acceptance]]
text = "The first sentence under the title says what the page is for, and docs/README.md prints it beside the title"
bound = false

[[acceptance]]
text = "docs/design/README.md and docs/design/grimble/README.md are gone; the index begins with the three pages to read first (charter.md, architecture.md, cli-contract.md in docs/design/shared)"
bound = false

[[acceptance]]
text = "Each of the 24 pages says in the present tense what holds, or moves below docs/scratch under an open ticket. A page that the model or the code names is decided by that: it stays and is rewritten. Undecided pages of one subject share one folder; if that makes more than eight, the coordinator lists them and the owner picks"
bound = false
+++

The owner agreed on 24 December 2026 (question 3), as the last step: it changes nearly every page, so it runs when the others are through, and alone. 198 pages carry a line with Status, Owner, Decisions, Audience, often Implementation. 24 design pages call themselves a proposal in their first lines; many of them describe what is built. Decision text with a snippet: docs/design/shared/pages-2026-12/README.md (PG3).

Plan: docs/design/shared/pages-2026-12/README.md, key PN15. The file tickets.json beside it names the ticket behind each key.
No story: upkeep of this repository's own pages and checks.
