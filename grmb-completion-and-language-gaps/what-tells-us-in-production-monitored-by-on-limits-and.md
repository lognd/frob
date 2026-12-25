+++
id = "01MAN776H38GHKDEKMS1PNTKWX"
title = "What tells us in production: `monitored_by` on limits, invariants and requirement rows"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-24T23:47:12Z"
updated = "2026-12-25T01:20:00Z"
idempotency_key = "review-2026-12-N23"
labels = ["no-story"]
scope = ["crates/grimble-model/**", "crates/grimble-bind/**", "packs/grimble-sysdesign/**", "docs/design/grimble/**"]

[[links]]
kind = "blocks"
target = "01MA2YTT0BKRGHGB5TK9CDQE58"

[[links]]
kind = "blocks"
target = "01MAN779T59KBM0NCVZ1YX7CBQ"

[[links]]
kind = "blocks"
target = "01MAN77AK3YWHZGSHKXQAB910Z"

[[acceptance]]
text = "Stands on `bound`, `invariant` and requirement rows (D47) and nowhere else"
bound = false

[[acceptance]]
text = "A row with only `monitored_by` still owes its evidence"
bound = false

[[acceptance]]
text = "A Prometheus rule file that alerts at `> 3` seconds, against a limit of `<= 1 s`, is MON002"
bound = false

[[acceptance]]
text = "Each new rule has its page, one fixture that fires and one that stays silent, and a message that says what to write"
bound = false

[[acceptance]]
text = "The word list, the one-page sheet and the formatter know the new words"
bound = false
+++

`bound latency <= 1 s monitored_by "ops/alerts.yml::asking_is_slow";`. Never demanded, never evidence. MON001: the alert is not in the file. MON002: it fires later than the limit allows; Unresolved while no pack can read that file. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D25). No story: a slice of the language design.
