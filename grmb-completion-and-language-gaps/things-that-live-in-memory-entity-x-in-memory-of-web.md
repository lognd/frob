+++
id = "01MANDDKZHB6F10E3SMJW2GWVR"
title = "Things that live in memory: `entity X { in memory of web; }`"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01M7ET180AEP11G148VAGD0PHX"
reporter = "lognd"
created = "2026-12-25T01:35:33Z"
updated = "2026-12-25T01:35:33Z"
idempotency_key = "review-2026-12-N41"
labels = ["no-story"]
scope = ["crates/grimble-model/**", "crates/grimble-bind/**", "docs/design/grimble/**"]

[[links]]
kind = "blocked-by"
target = "01M7EXWG7K34V5QK0JCWWEHDM8"

[[acceptance]]
text = "Fixture: the loop of D39 without its last line is ENT004"
bound = false

[[acceptance]]
text = "`only`, `owner` and migration lines are refused there; an entity in a store without `key` is an Error"
bound = false

[[acceptance]]
text = "The word list, the one-page sheet and the formatter know the new words"
bound = false
+++

One for each running copy, or with a `key` one per key. `initial S;` without `by`, `by` may name a function. Without `final`, every state needs a way back to the first one (ENT004). `shared` keeps the lock and nothing else. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D39, D03). No story: a slice of the language design.
