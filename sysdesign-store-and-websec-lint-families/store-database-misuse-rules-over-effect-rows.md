+++
id = "01M38BCP8YSPMT8SG9Y3VM7F8C"
title = "STORE: database misuse rules over Effect rows"
type = "epic"
category = "todo"
priority = "medium"
parent = "01MA2PTCHWCT8EHXTRFS62YRSH"
reporter = "agent"
created = "2026-09-24T00:00:00Z"
updated = "2026-12-25T14:42:22Z"
aliases = ["T-6430"]
labels = ["v1-cluster:B1", "area:grimble", "triage:accepted", "milestone:0.538.0"]

[[acceptance]]
text = "No child needs `attr engine` or a new model word"
bound = false

[[acceptance]]
text = "Guessing rules use `hint`"
bound = false
+++

Rules read `Effect` facts and the shipped [[engine]] table, named by family and slug.

Why this text is new: The client library names the product; there is no engine attribute; guesses only hint. Decided in D53, D54, D51 (docs/design/shared/open-points-2026-12/03-language.md#d53, #d54, #d51). The old text stands in the history of this ticket.
