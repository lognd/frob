+++
id = "01MANDD60S3YV5MGEMSADX2JZT"
title = "What the model names and what the program runs are the same"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-25T01:35:19Z"
updated = "2026-12-25T01:40:49Z"
idempotency_key = "review-2026-12-N32"
labels = ["no-story"]
scope = ["crates/grimble-bind/**", "crates/grimble-check/**", "docs/design/grimble/**"]

[[links]]
kind = "blocks"
target = "01M1T07NW17AMRFCRYHD2KJ3PP"

[[links]]
kind = "blocks"
target = "01M6D467WZHQJNATQBHTZ11GQA"

[[links]]
kind = "blocked-by"
target = "01M7EXV0XPHS7T0P2N7DB4NZH3"

[[links]]
kind = "blocked-by"
target = "01MANDD295MS66SMH0NZTYHK91"

[[acceptance]]
text = "A tested function that no route, command or timer calls is PLAN046; an `accept` on it is refused (MDL013) and the message offers `planned`"
bound = false

[[acceptance]]
text = "A page whose component stands in no route is PLAN046"
bound = false

[[acceptance]]
text = 'A new route in a node that takes a flow from a less trusted one is PLAN057. The ones that exist when the rule arrives go into the baseline. `exempt PLAN057 at "file::name" owner= because=` is the way out for health checks and the like'
bound = false

[[acceptance]]
text = "PLAN057 also asks the commands of a node with a `cli` step; the test profile_coverage.rs in crates/frob-docgen can go when it does"
bound = false

[[acceptance]]
text = "The case in F18KDVY (a purge nothing starts) and the one in VWSJX8H (pages without a route) are fixtures"
bound = false

[[acceptance]]
text = "Each new rule has its page, one fixture that fires and one that stays silent, and a message that says what to write"
bound = false
+++

PLAN046: a step or a page names a place that nothing starts. PLAN057: a route, subscription or command that no step names. It was planned for any public code and switched off (grmb-r2-verification.md, G08); it also takes over `port-unmodelled` (boundaries.md:101), which needed the word `consumer`. VMOD025: the running program reaches a `double` or test code. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D32). No story: a slice of the language design.
