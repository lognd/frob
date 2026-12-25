+++
id = "01MANM52NXE6A4PHTDN9GDNX2C"
title = "`documented_by`: an item of the model names the section that explains it"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01M4H0WWHV461NXWVCCNKAH3YP"
reporter = "lognd"
created = "2026-12-25T03:33:14Z"
updated = "2026-12-25T14:44:46Z"
idempotency_key = "pages-2026-12-PN16"
labels = ["no-story"]
scope = ["docs/design/grimble/**", "crates/grimble-model/**", "crates/grimble-bind/**", "crates/grimble/**", "crates/frob-doc/**", "design/**"]

[[links]]
kind = "blocked-by"
target = "01MAN76QYX9ZTB80E24TTZWGSZ"

[[acceptance]]
text = '`documented_by "docs/x.md#section";` may stand on every item with a body, once; a second one is an error that names both lines'
bound = false

[[acceptance]]
text = "The page and the section exist, the page is a written one and not below docs/scratch; else an error at the line"
bound = false

[[acceptance]]
text = "An `artifact` needs `documented_by` or `ref` (MDL014 asks for `ref` alone today, crates/grimble-model/src/check.rs:3491)"
bound = false

[[acceptance]]
text = '`ref "docs/..."` is MDL000 and the message prints the finished new line; the 45 lines under design/ are rewritten, and so are the examples of the language review (decisions 9 to 12, 47 and 48, 06-cheat-sheet.md, 04-worked-example.grmb); `ref` to a place in the code stays'
bound = false

[[acceptance]]
text = "What reads an artifact's `ref` today reads both (crates/grimble-bind/src/model.rs:1174): `grimble status --view vmodel` prints the same before and after"
bound = false

[[acceptance]]
text = "`contract sibling_document` (design/model.grmb) and the four claims (one there, three in design/usecases/constraints.grmb) name their section"
bound = false

[[acceptance]]
text = "`grimble status --view docs` lists the items with their section and the items without one, goals of people first, and calls neither wrong"
bound = false

[[acceptance]]
text = "`frob refactor move` rewrites the lines when a page moves (design/ is outside the reach of `frob doc remap` today, crates/frob-doc/src/rewrite.rs:25)"
bound = false

[[acceptance]]
text = "The word list, the one-page sheet (docs/design/grimble/review-2026-12/06-cheat-sheet.md, or where it stands by then) and the formatter know the word"
bound = false

[[acceptance]]
text = "For a requirement the section behind `documented_by` belongs to the promise: a change of it asks for the yes of D61"
bound = false
+++

After TTZWGSZ, because both rewrite the same parser files and the files under design/. Decision text with a snippet: docs/design/shared/pages-2026-12/README.md (PG5).

Plan: docs/design/shared/pages-2026-12/README.md, key PN16. The file tickets.json beside it names the ticket behind each key.
No story: upkeep of this repository's own pages and checks.

Why this text is new: `frob doc remap` joins `frob refactor move`. Decided in FL23 (docs/design/shared/open-points-2026-12/04-frob.md#fl23). The old text stands in the history of this ticket.
