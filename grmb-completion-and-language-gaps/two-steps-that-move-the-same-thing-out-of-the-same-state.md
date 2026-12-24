+++
id = "01MAN76ZT7DGAH2XX1229G9NQE"
title = "Two steps that move the same thing out of the same state need the same lock"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01M7ET180AEP11G148VAGD0PHX"
reporter = "lognd"
created = "2026-12-24T23:47:05Z"
updated = "2026-12-24T23:47:40Z"
idempotency_key = "review-2026-12-N13"
labels = ["no-story"]
scope = ["crates/grimble-bind/**", "crates/grimble-check/**"]

[[links]]
kind = "blocks"
target = "01MAN77AK3YWHZGSHKXQAB910Z"

[[acceptance]]
text = "Fires for two steps without a lock and for two steps with different ones; is silent when both are serialized per the thing, or both per one entity whose key the thing's contract carries"
bound = false

[[acceptance]]
text = "A line that moves nothing does not count"
bound = false

[[acceptance]]
text = "Each new rule has its page, one fixture that fires and one that stays silent, and a message that says what to write"
bound = false
+++

`idempotent` protects a step from itself, not from another step. Two different steps that leave the same state in two scenarios need one lock between them: both `serialized per` the thing, or both per one entity whose key stands in the thing's contract (a payout row names its account). Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D02). No story: a slice of the language design.
