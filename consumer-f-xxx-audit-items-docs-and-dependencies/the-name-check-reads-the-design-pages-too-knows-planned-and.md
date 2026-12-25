+++
id = "01MANM4ZMH7BNYKN00MRNBB30B"
title = "The name check reads the design pages too, knows `(planned)`, and parses the examples"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01M4H0WWHV461NXWVCCNKAH3YP"
reporter = "lognd"
created = "2026-12-25T03:33:11Z"
updated = "2026-12-25T03:33:11Z"
idempotency_key = "pages-2026-12-PN10"
labels = ["no-story"]
scope = ["crates/frob/tests/siblings/**", "crates/gob-mdtest/**"]

[[links]]
kind = "blocked-by"
target = "01MANM4QMKTSESMQNRHGB57GZF"

[[acceptance]]
text = "Given `grimble packs update` on a design page and no such command, then the check names the line and the two ways out: write `(planned)` behind it, or take it out"
bound = false

[[acceptance]]
text = "Given `(planned)` behind the name, in its table row or in a heading above it, then it is silent, if an open ticket names the thing or implements a design row that delivers it"
bound = false

[[acceptance]]
text = "Given the thing exists and `(planned)` still stands behind it or in its row, then the check says to take the word away"
bound = false

[[acceptance]]
text = "Given a path in backticks that begins with a folder of the repository and leads nowhere, then the check names it"
bound = false

[[acceptance]]
text = 'Given a name in backticks that is mentioned because it does not exist, then the message says: write it without backticks, or below a heading "Refused"; names below such a heading are not checked (documentation.md:45 is the first case)'
bound = false

[[acceptance]]
text = "Given a `grmb` or `grl` example outside a planned section that does not parse, then the check names its line"
bound = false

[[acceptance]]
text = "docs_rule_ids.allow takes no new row `planned`: the word on the page replaces it. Retired, reserved, diagnostic and mapped stay as they are"
bound = false

[[acceptance]]
text = "What fails today stands in lists that can only shrink, and the whole check runs in less than ten seconds"
bound = false
+++

Two tests do most of it already: crates/frob/tests/siblings/docs_drift.rs (commands, flags, settings; today only README, guides, packs, why and contributing) and docs_rule_ids.rs (rule names, on all pages). They stay tests of this repository, in the group of structural tests that runs before landing (FN06 of the throughput plan). Decision text with a snippet: docs/design/shared/pages-2026-12/README.md (PG3, PG4).

Plan: docs/design/shared/pages-2026-12/README.md, key PN10. The file tickets.json beside it names the ticket behind each key.
No story: upkeep of this repository's own pages and checks.
