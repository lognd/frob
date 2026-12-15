+++
id = "01M9NNF68N1CJADVY47G2BY1CZ"
title = "Handle typed without the ~ fails 'no ticket matches' with remedy ticket list; show and accept the handle form"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-12T17:40:32Z"
updated = "2026-12-15T15:38:25Z"
labels = ["no-criteria"]

[[acceptance]]
text = "Given a ticket handle typed without the leading tilde, when frob work runs on it, then it resolves the ticket instead of failing with no ticket matches"
bound = false
+++

frob ticket new prints handle ~7D8QJ32, but frob work 7D8QJ32 fails E-TICKET-NOT-FOUND 'no ticket matches' with remedy 'frob ticket list'. Accept a bare handle or say 'handles start with ~'. Pilot 2026-12g finding 11.
