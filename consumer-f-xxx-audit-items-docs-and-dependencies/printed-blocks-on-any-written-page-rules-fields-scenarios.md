+++
id = "01MANM50TF83X91YAG6BVD1ERV"
title = "Printed blocks on any written page: rules, fields, scenarios"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01M4H0WWHV461NXWVCCNKAH3YP"
reporter = "lognd"
created = "2026-12-25T03:33:12Z"
updated = "2026-12-25T14:48:58Z"
idempotency_key = "pages-2026-12-PN12"
labels = ["no-story"]
scope = ["crates/gob-dev/src/**", "crates/gob-check/src/sibling_doc.rs", "docs/schemas/sibling.json", "docs/design/shared/sibling-contract.md", "docs/design/grimble/LANGUAGE.md"]

[[links]]
kind = "blocked-by"
target = "01MANM4QMKTSESMQNRHGB57GZF"

[[links]]
kind = "blocked-by"
target = "01MAPT93DJVK929RATQVPRDXWY"

[[acceptance]]
text = "`gen:rules:FLOW` prints the rules of a family with name and first sentence; `gen:fields:sibling_document` prints the fields of the contract's shape with type, needed or not, and their doc comment; `gen:scenario:NAME` prints what `grimble scenario show` prints"
bound = false

[[acceptance]]
text = "An unknown printer or argument is an error that lists the ones that exist"
bound = false

[[acceptance]]
text = "What the 18 typed rows of docs/design/shared/sibling-contract.md 3.2 say beyond the comments (when a version counts, the six knobs of `compute`, how `packs` is sorted and hashed) stands in the comments of crates/gob-check/src/sibling_doc.rs, or in a sentence below the table when it is a reason"
bound = false

[[acceptance]]
text = "Section 3.2 is such a block: `not_run` and `weakened_by_config` are in it, and the sentence about the only optional keys is corrected"
bound = false

[[acceptance]]
text = "The same commit gives the same bytes: no date, no count from the ledger, no network"
bound = false
+++

The pattern exists for one list on one page: `<!-- gen:keywords:start -->` in LANGUAGE.md, with the page fixed in the code (crates/gob-dev/src/render/keywords.rs:15). It becomes a table of printers that works on every written page. Decision text with a snippet: docs/design/shared/pages-2026-12/README.md (PG4, PG6).

Plan: docs/design/shared/pages-2026-12/README.md, key PN12. The file tickets.json beside it names the ticket behind each key.
No story: upkeep of this repository's own pages and checks. Section 3.2 changes with F31 (~VPRDXWY) (`gob.sibling/2`); print the block from the new shape.

Why this text is new: The document between the programs changes first. Decided in FL23 (docs/design/shared/open-points-2026-12/04-frob.md#fl23). The old text stands in the history of this ticket.
