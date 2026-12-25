+++
id = "01MANDDYEVX9TGHC9C3N0YNJ7H"
title = "Pack rows for images and runbooks"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-25T01:35:44Z"
updated = "2026-12-25T01:35:44Z"
idempotency_key = "review-2026-12-N47"
labels = ["no-story"]
scope = ["packs/grimble-sysdesign/**", "crates/grimble-ci/**"]

[[links]]
kind = "blocked-by"
target = "01M7EXWGM03FKWDJ0C297XDMHW"

[[acceptance]]
text = "Both rows fire on a copy of the audited case and are silent on a good file"
bound = false

[[acceptance]]
text = "A file the reader does not understand is Unresolved"
bound = false

[[acceptance]]
text = "Each new rule has its page, one fixture that fires and one that stays silent, and a message that says what to write"
bound = false
+++

GUAR011: the image does not hold what the started code imports or calls. GUAR012: a runbook or a script names a command, a path or a unit that does not exist. Both come from audits (F18KDVY). GUAR010, the browser policy, is R65. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D47, D28). No story: a slice of the language design.
