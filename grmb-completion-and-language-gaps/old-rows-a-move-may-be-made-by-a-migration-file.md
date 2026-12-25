+++
id = "01MAN76Z2REH60KNRG0WXXXZNA"
title = "Old rows: a move may be made by a migration file"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01M7ET180AEP11G148VAGD0PHX"
reporter = "lognd"
created = "2026-12-24T23:47:04Z"
updated = "2026-12-25T14:48:21Z"
idempotency_key = "review-2026-12-N12"
labels = ["no-story"]
scope = ["crates/grimble-bind/**", "crates/grimble-model/**", "crates/frob-release/**"]

[[links]]
kind = "blocks"
target = "01MAN777T9ET45TFJG27T6EKPJ"

[[links]]
kind = "blocks"
target = "01MAN77AK3YWHZGSHKXQAB910Z"

[[acceptance]]
text = "A released state that left the enum without a line is ENT008. The last released states are read from the model at the newest release tag; no tag means no released state"
bound = false

[[acceptance]]
text = "A file that does not write the table is Unresolved, not a pass"
bound = false

[[acceptance]]
text = "The leftover line is ENT009"
bound = false

[[acceptance]]
text = "Each new rule has its page, one fixture that fires and one that stays silent, and a message that says what to write"
bound = false
+++

`queued -> requested by "migrations/0043.sql";` may name a state that only the last release had. Such a past state is left out of ENT003 to ENT007. The file must be seen to write the table of the entity, otherwise Unresolved. After the next release the line is reported as left over. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D26). No story: a slice of the language design.

Why this text is new: Nothing is stored for this: git holds the last release. Decided in FL21 (docs/design/shared/open-points-2026-12/04-frob.md#fl21). The old text stands in the history of this ticket.
