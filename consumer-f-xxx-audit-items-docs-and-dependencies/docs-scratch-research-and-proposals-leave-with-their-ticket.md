+++
id = "01MANM4Z1BVN60WJE8DVD1HRXM"
title = "docs/scratch: research and proposals leave with their ticket (DOC009)"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01M4H0WWHV461NXWVCCNKAH3YP"
reporter = "lognd"
created = "2026-12-25T03:33:10Z"
updated = "2026-12-25T14:48:03Z"
idempotency_key = "pages-2026-12-PN09"
labels = ["no-story"]
scope = ["crates/frob-obligations/**", "crates/frob-land/**", "crates/gob-config/**", "crates/gob-dev/src/render/docs_index.rs"]

[[links]]
kind = "blocked-by"
target = "01MANM4QMKTSESMQNRHGB57GZF"

[[acceptance]]
text = "Given docs/scratch/K7Q2HM4-lease-expiry/ and an open ticket K7Q2HM4, then nothing is reported, also when another ticket put the folder there and has landed"
bound = false

[[acceptance]]
text = "Given the ticket is closed or unknown, then an error says: move what was decided to its page, delete the folder"
bound = false

[[acceptance]]
text = "Given a file outside the folder names a path in it, then an error at that line; a ticket may name it, and so does the generated index"
bound = false

[[acceptance]]
text = "Given nine folders and `[rules.DOC009] scratch_max = 8` (the default), then an error lists the folders with their tickets; it is judged on the tree that lands, so two tickets cannot slip past it side by side"
bound = false

[[acceptance]]
text = "Given ticket K7Q2HM4 lands and its folder is still in the merged tree, then the landing is refused with the same message"
bound = false

[[acceptance]]
text = 'Given a table of recommendations in the folder with a row that has neither a ticket nor "rejected, because", then the folder cannot go (WORK031)'
bound = false

[[acceptance]]
text = "DOC002 looks into docs/scratch; DOC007, the name check and the copy check do not"
bound = false

[[acceptance]]
text = 'docs/README.md lists the folders in a section of its own, "Not decided"'
bound = false
+++

The owner agreed on 24 December 2026 to eight folders and wants to look at the number again a month after this lands (question 4). New work only: what stands in docs/design today leaves by PN04 to PN07 and PN15, or with the tickets that name it. The folder carries the handle of the ticket that waits for the answer, or of an epic: the research lands first. The rule looks at landing, not at closing, so it holds before and after the throughput plan (there a ticket closes only after the full test run). Decision text with a snippet: docs/design/shared/pages-2026-12/README.md (PG2).

Plan: docs/design/shared/pages-2026-12/README.md, key PN09. The file tickets.json beside it names the ticket behind each key.
No story: upkeep of this repository's own pages and checks.

Why this text is new: A number stands under its rule. Decided in D56 (docs/design/shared/open-points-2026-12/03-language.md#d56). The old text stands in the history of this ticket.
