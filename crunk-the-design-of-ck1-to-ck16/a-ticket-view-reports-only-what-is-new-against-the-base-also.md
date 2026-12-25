+++
id = "01M9R5GS4V7DQ7KMV6V88Y8P5Z"
title = "A ticket view reports only what is new against the base, also from grimble and crunk"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01M963JGH7Y2B8R40XTJFW5WA9"
reporter = "lognd"
created = "2026-12-13T16:59:30Z"
updated = "2026-12-25T14:48:55Z"
labels = ["no-story"]

[[links]]
kind = "blocked-by"
target = "01MAPT91EWW5SSDVAN3D68TRGQ"

[[acceptance]]
text = "A ticket that changes only documentation shows no old finding of grimble or crunk"
bound = false

[[acceptance]]
text = 'The check, the view and the landing call one function for "new against the base"'
bound = false
+++

`frob check --ticket` shows findings of the sibling programs from files the ticket did not touch. The comparison of the landing (`base_findings`) moves into frob-check and is used by the check, the view and the landing. frob no longer passes `--ticket-scope`. Needs F18 (~D68TRGQ).

Why this text is new: Small point 14 of page 04: one function says what is new. Decided in docs/design/shared/open-points-2026-12/01-crunk.md. The old text stands in the history of this ticket.
