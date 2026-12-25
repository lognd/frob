+++
id = "01MANDDNP0VRG3RP54A7B3K1PX"
title = "Strangers meet a `limit`"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-25T01:35:35Z"
updated = "2026-12-25T01:35:58Z"
idempotency_key = "review-2026-12-N42"
labels = ["no-story"]
scope = ["crates/grimble-model/**", "crates/grimble-bind/**", "docs/design/grimble/**"]

[[links]]
kind = "blocks"
target = "01MAN77AK3YWHZGSHKXQAB910Z"

[[links]]
kind = "blocked-by"
target = "01M9X0DW8AKN5YK27C97NNQ0GC"

[[links]]
kind = "blocked-by"
target = "01MA2YT6CJ2CZZBMR5PS33HS5R"

[[links]]
kind = "blocked-by"
target = "01MANDDJFPTEWK38F0B665DPKA"

[[acceptance]]
text = "An `endorse` boundary `for sends` without a `limit` is FLOW003; one `for returns` needs none"
bound = false

[[acceptance]]
text = "FLOW024: the `rate` of a flow is above the `limit` of its boundary; asked only when both have the same `per`"
bound = false

[[acceptance]]
text = "The way in does not go through the limiter: VMOD024"
bound = false

[[acceptance]]
text = "The test of a limit asks too often through the way in; one that sets the counter itself is VMOD018. The lockout of PRGDJ7B H3-1 is the fixture"
bound = false

[[acceptance]]
text = "`per caller.address` takes a field of a contract as the key; a limiter that takes the address from somewhere else is VMOD024"
bound = false

[[acceptance]]
text = "The case of 1BKXXFD, an unauthenticated route that returns personal data without a limit, is a fixture"
bound = false

[[acceptance]]
text = "The models under design/ need no new line"
bound = false

[[acceptance]]
text = "Each new rule has its page, one fixture that fires and one that stays silent, and a message that says what to write"
bound = false

[[acceptance]]
text = "The word list, the one-page sheet and the formatter know the new words"
bound = false
+++

`limit 5 req/min per customer enforced_by "shop/limits.py::ASK" verified_by "...";` in an `endorse` boundary, all three parts. `rate` on the flow stays the load we expect. This changes FLOW003, which asks for a `rate`, and only of `foreign` nodes. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D40, D30). No story: a slice of the language design.
