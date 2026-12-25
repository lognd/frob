+++
id = "01MANDDF8HZXJ27GB66QS5SN3E"
title = "Who may add, change and delete: `only api adds, changes;`"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01M7ET180AEP11G148VAGD0PHX"
reporter = "lognd"
created = "2026-12-25T01:35:29Z"
updated = "2026-12-25T14:47:20Z"
idempotency_key = "review-2026-12-N38"
labels = ["no-story"]
scope = ["crates/grimble-model/**", "crates/grimble-bind/**", "docs/design/grimble/**"]

[[links]]
kind = "blocks"
target = "01MAN77AK3YWHZGSHKXQAB910Z"

[[links]]
kind = "blocked-by"
target = "01MAN76WZVZRMN20HZW0AWK372"

[[acceptance]]
text = "ENT001 and ENT002 are reported per verb: `UPDATE` changes, `DELETE` and `TRUNCATE` delete, an upsert adds and changes, `save()` needs both or is Unresolved"
bound = false

[[acceptance]]
text = "`writes` beside one of the three is refused"
bound = false

[[acceptance]]
text = "Migration files may do what `only` forbids"
bound = false

[[acceptance]]
text = "`erases Pii` that meets an entity which nobody deletes or changes is FLOW013"
bound = false

[[acceptance]]
text = "The word list, the one-page sheet and the formatter know the new words"
bound = false

[[acceptance]]
text = "`ON DELETE CASCADE`: whoever deletes the row of the parent also deletes the rows below it. The finding names the constraint, and `only X deletes` on the lower entity counts it"
bound = false
+++

Three verbs beside `writes`, which means all three. An audit log is `only api adds;`. Answers the wish of 30PKJ08 (`append_only`), which only version 1 has. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D37). No story: a slice of the language design.

Why this text is new: Small point 19: a delete that the database does by itself counts too. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
