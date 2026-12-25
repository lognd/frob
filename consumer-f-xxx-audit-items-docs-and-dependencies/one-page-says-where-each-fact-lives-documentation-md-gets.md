+++
id = "01MANM4R9PYYGRGBSWP7MPZHCB"
title = "One page says where each fact lives: documentation.md gets shorter"
type = "docs"
category = "todo"
priority = "medium"
points = 3
parent = "01M4H0WWHV461NXWVCCNKAH3YP"
reporter = "lognd"
created = "2026-12-25T03:33:03Z"
updated = "2026-12-25T03:33:03Z"
idempotency_key = "pages-2026-12-PN02"
labels = ["no-story"]
scope = ["docs/design/shared/documentation.md", "docs/design/grimble/work-truth.md", "docs/design/grimble/authoring-surface.md", "docs/contributing/agents.md", "docs/reference/fidelity.md", "docs/reference/tool-stages.md", "docs/guides/**", "docs/design/shared/code-model.md", "docs/design/shared/rules.md", "crates/frob-obligations/src/legacy.rs", "crates/frob-obligations/tests/mdtest/todo001.md", "crates/frob/tests/siblings/docs_rule_ids.allow", "docs/decisions/decisions.toml", "docs/decisions/README.md"]

[[links]]
kind = "blocked-by"
target = "01MANM4QMKTSESMQNRHGB57GZF"

[[acceptance]]
text = 'documentation.md has the table "where each fact lives"; apart from the page plan, which leaves, no page has a second one'
bound = false

[[acceptance]]
text = "Chapter 10 and its table of rules are gone, and docs_rule_ids.allow has no SYNC row"
bound = false

[[acceptance]]
text = "D84 leaves docs/decisions/decisions.toml together with its heading in documentation.md, because this decision replaces it; `cargo dev gen decisions` runs, and no page that stays names D84"
bound = false

[[acceptance]]
text = "No other page has a rule of its own for retiring a page"
bound = false

[[acceptance]]
text = "docs/reference holds generated pages only: fidelity.md and tool-stages.md, both written by hand, move to docs/guides, and the lines that name them follow"
bound = false

[[acceptance]]
text = "docs/contributing/agents.md says in five lines: where research goes, what `(planned)` means, who writes generated pages, what `documented_by` is for, that git keeps deleted pages"
bound = false
+++

The owner agreed on 24 December 2026 (question 5). Sections 1 and 2 and chapter 10 of docs/design/shared/documentation.md (941 lines today) are replaced by the table and the rules of the page plan. Section 3, the table of what is generated from what, stays and takes in the rules of PG6; the version number leaves the marker it shows (PN19). The rules for retiring a page go (work-truth.md:152, :153, :218, authoring-surface.md:127; the fifth, notes/README.md:9, goes with that page in PN06). What is not built any more leaves the page: included text, pairs of sections, `frob:defines`, the crate gob-docsync, the 17 SYNC rules. Decision text with a snippet: docs/design/shared/pages-2026-12/README.md (PG1, PG2, PG4, PG6).

Plan: docs/design/shared/pages-2026-12/README.md, key PN02. The file tickets.json beside it names the ticket behind each key.
No story: upkeep of this repository's own pages and checks.
