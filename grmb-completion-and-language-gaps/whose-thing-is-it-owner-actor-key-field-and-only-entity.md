+++
id = "01MAN77139HQS2ZQQYQYE7EAYX"
title = "Whose thing is it: `owner ACTOR key FIELD` and `only ENTITY.owner`"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-24T23:47:06Z"
updated = "2026-12-24T23:47:40Z"
idempotency_key = "review-2026-12-N15"
labels = ["no-story"]
scope = ["crates/grimble-model/**", "crates/grimble-bind/**", "docs/design/grimble/**"]

[[links]]
kind = "blocks"
target = "01MAN77AK3YWHZGSHKXQAB910Z"

[[acceptance]]
text = "`GET /balance?account_id=...` without `only account.owner` is WHO004"
bound = false

[[acceptance]]
text = "`exempt WHO004 on STEP owner= because=` is the way out for public things"
bound = false

[[acceptance]]
text = "The named guard must be called with the thing or its key; if the tool cannot see that, Unresolved"
bound = false

[[acceptance]]
text = "The walk (N11) never takes the outcome after `else` for an answer about the state of the thing (D01)"
bound = false

[[acceptance]]
text = "Each new rule has its page, one fixture that fires and one that stays silent, and a message that says what to write"
bound = false

[[acceptance]]
text = "The word list, the one-page sheet and the formatter know the new words"
bound = false
+++

An entity says who owns one and which field says so. A step says `only account.owner, support else forbidden enforced_by "...";`. WHO004: an actor who can be the owner sends a request that carries the key of the thing, and the step does not say `ENTITY.owner`. Broken access control is number one on the OWASP list. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D08). No story: a slice of the language design.
