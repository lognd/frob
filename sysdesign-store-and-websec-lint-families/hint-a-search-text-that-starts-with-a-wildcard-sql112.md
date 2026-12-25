+++
id = "01M3AXSD80C8G3KZH96SW6V62Y"
title = "Hint: a search text that starts with a wildcard (SQL112)"
type = "task"
category = "todo"
priority = "low"
points = 1
parent = "01M3AXSD9N6EMFMTKASSQETY9D"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:47:47Z"
aliases = ["T-6400"]
labels = ["milestone:0.538.0", "v1-cluster:B1", "area:grimble", "triage:accepted", "no-story"]
scope = ["src/frob/store/_relational.py", "tests/fixtures/store/store205-relational-like-no-index/**"]

[[links]]
kind = "blocked-by"
target = "01M3AXSD8EJE4SFMVFJJF41NMA"

[[acceptance]]
text = "SQL112 of D59 fires as printed"
bound = false

[[acceptance]]
text = "A pattern that starts with a letter is silent"
bound = false

[[acceptance]]
text = "It stands in `frob next` and never in `check`"
bound = false

[[acceptance]]
text = "A `$regex` of MongoDB that begins with a wildcard gives the same hint"
bound = false
+++

`LIKE '%x'` reads every row unless a trigram index helps, and no file says whether one is there. So it is a hint. See D59.

Why this text is new: D59. Decided in D51, D53, D59 (docs/design/shared/open-points-2026-12/03-language.md#d51, #d53, #d59). The old text stands in the history of this ticket.
