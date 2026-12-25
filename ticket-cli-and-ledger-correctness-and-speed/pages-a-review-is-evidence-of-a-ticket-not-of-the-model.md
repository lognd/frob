+++
id = "01M38BCNM8NMNAJZNY7HFD9PDF"
title = "Pages: a review is evidence of a ticket, not of the model"
type = "task"
category = "todo"
priority = "low"
points = 1
parent = "01MAGAR2V3A5G3QWXKEM4AGEYB"
reporter = "human"
created = "2026-09-24T00:00:00Z"
updated = "2026-12-25T14:46:19Z"
aliases = ["T-5768"]
labels = ["v1-cluster:B3d", "triage:accepted", "no-story"]
scope = ["src/frob/tickets/_evidence.py", "tests/system/test_cli_evidence_enforcement.py", "docs/design/grmb-spec.md"]

[[acceptance]]
text = "The three places say that a review belongs to the ticket, and no page lets a model item name one as its proof"
bound = false
+++

Correct docs/design/shared/sibling-contract.md:321-325, docs/design/grimble/grmb-selectors-exceptions.md:371 and docs/design/shared/code-model.md:596. No code.

Why this text is new: Small point 9 of page 04: a review belongs to the ticket, never to a model item. Decided in small point 9 of docs/design/shared/open-points-2026-12/04-frob.md#small. The old text stands in the history of this ticket.
