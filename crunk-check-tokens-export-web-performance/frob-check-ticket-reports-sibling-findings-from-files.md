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
updated = "2026-12-25T14:41:08Z"
labels = ["no-story"]
+++

Pilot21. Ticket scope api/**, only api/src/main/java/shop/OrderService.java changed. In the ticket worktree, 'frob check --ticket ~JB2Q4WE --text' lists as in-ticket errors: web/src/App.tsx COV001, CRAFT012 and COLOR001 (crunk), and design/model.grmb CAP001/CAP002 (grimble). None of those files are in scope or the diff. Only unresolved findings land in the '24 more finding(s) outside this ticket's diff' bucket. A ticket author is blocked by a TSX colour error they never touched. Expected: sibling findings filtered to the ticket's touched files, or whole-repo design findings clearly labelled as such.
