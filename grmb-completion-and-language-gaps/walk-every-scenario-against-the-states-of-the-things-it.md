+++
id = "01MAN76YE30BEH4AGCCK66Z981"
title = "Walk every scenario against the states of the things it touches"
type = "task"
category = "todo"
priority = "medium"
points = 8
parent = "01M7ET180AEP11G148VAGD0PHX"
reporter = "lognd"
created = "2026-12-24T23:47:04Z"
updated = "2026-12-25T14:46:37Z"
idempotency_key = "review-2026-12-N11"
labels = ["no-story"]
scope = ["crates/grimble-bind/**", "crates/grimble-model/**"]

[[links]]
kind = "blocks"
target = "01MAN76Z2REH60KNRG0WXXXZNA"

[[links]]
kind = "blocks"
target = "01MAN770EY6TJPY3QDC9ZA9G93"

[[links]]
kind = "blocks"
target = "01MAN77139HQS2ZQQYQYE7EAYX"

[[links]]
kind = "blocks"
target = "01MAN772KRWYK1KS95SF27YVDP"

[[links]]
kind = "blocks"
target = "01MAN775S5RNQ6MXRQ7RBWCFS7"

[[acceptance]]
text = "A fixture holds the states of `payout` and the scenarios `pay`, `settle` and `refund_by_hand` of 04-worked-example.grmb, without the clauses that other tickets bring (`invariant`, `only`), and the walk is clean on it"
bound = false

[[acceptance]]
text = "With `timeout => system.refunds` in scenario `pay` it reports ENT006 and names the state `in_doubt`; sending again after `already` reports ENT007"
bound = false

[[acceptance]]
text = "The message shows the path, the states and the lines that led there"
bound = false

[[acceptance]]
text = "The rule page says what the walk cannot see: another run in between, and two things of one kind on one path"
bound = false

[[acceptance]]
text = "The scenario `grimble check` in crates/gob-dev/profile.toml stays inside its `budget_ms`"
bound = false

[[acceptance]]
text = "Each new rule has its page, one fixture that fires and one that stays silent, and a message that says what to write"
bound = false
+++

Along each path keep the set of states a thing can be in. It starts as any; `initial` and every matching line narrow it. The exact rules (what `retry`, `repeat`, inserted steps and harms do) stand in D01. ENT006: no possible state has a line for the step. ENT007: the thing may be in a state for which the step has no answer (a step with an outcome outside the table, such as wrong_state, has one). Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D01, D04). No story: a slice of the language design.

Why this text is new: Criterion 5 names line 471 of crates/gob-dev/profile.toml. On origin/dev-next the scenario "grimble check" starts at line 492. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
