+++
id = "01MAN772KRWYK1KS95SF27YVDP"
title = "Hostile use: `adversary;` on an actor and `scenario S blocks HARM`"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-24T23:47:08Z"
updated = "2026-12-25T14:45:51Z"
idempotency_key = "review-2026-12-N17"
labels = ["no-story"]
scope = ["crates/grimble-model/**", "crates/grimble-bind/**", "design/**", "docs/design/grimble/**"]

[[links]]
kind = "blocks"
target = "01MAN77AK3YWHZGSHKXQAB910Z"

[[acceptance]]
text = "A harm without a `blocks` scenario is THR001"
bound = false

[[acceptance]]
text = "A path to `end err` on which no step had another outcome is THR002"
bound = false

[[acceptance]]
text = "The walk (N11) and order claims (N16) do not judge a path that ends in `end err` of a `blocks` scenario, and WHO001 (R05 (~FYRX3XT)) does not ask there who performs a step"
bound = false

[[acceptance]]
text = "`satisfies` on a harm and `blocks` on a normal goal are refused"
bound = false

[[acceptance]]
text = "`grimble explain plan` prints `3 harms listed, all blocked`, and no message says `safe`"
bound = false

[[acceptance]]
text = "design/usecases/frob.grmb models the agent that wants a green tick, with the ways that FL15, FL21 and FL29 leave open: a test that does not fit the sentence, a weaker test, a yes from itself. `agent_attests` uses the tests that exist"
bound = false

[[acceptance]]
text = "Each new rule has its page, one fixture that fires and one that stays silent, and a message that says what to write"
bound = false

[[acceptance]]
text = "The word list, the one-page sheet and the formatter know the new words"
bound = false
+++

The goals of an adversary are harms. In a `blocks` scenario the adversary performs the actor steps, whoever owns them. `end ok` means the defence held and owes a test; `end err(x)` names the harm and owes none. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D07). No story: a slice of the language design.

Why this text is new: The ways to a green tick changed with FL15, FL21 and FL29. Decided in FL29 (docs/design/shared/open-points-2026-12/04-frob.md#fl29). The old text stands in the history of this ticket.
