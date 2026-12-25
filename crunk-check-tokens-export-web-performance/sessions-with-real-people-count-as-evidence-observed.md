+++
id = "01MAPTB49R5M0HFK01E8XNR91G"
title = "Sessions with real people count as evidence: `observed`"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PT9FREMZ9KWERVWS4T09B"
reporter = "lognd"
created = "2026-12-25T14:40:38Z"
updated = "2026-12-25T14:40:38Z"
idempotency_key = "open-2026-12-C22"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/crunk-spec/**", "crates/grimble-bind/**", "crates/grimble-check/**"]

[[links]]
kind = "blocked-by"
target = "01M9X0DP5W0RCTVJ91YFV38CSJ"

[[links]]
kind = "blocked-by"
target = "01MAPTADYPH1MAM9WB8A2EVEBQ"

[[acceptance]]
text = "The file of CK11 loads; `people` is a number; a mail address, a phone number or a path to a recording is refused. Names are for the reviewer, because no program can tell them from other words"
bound = false

[[acceptance]]
text = "`observed` is never the second kind of `evidence 2 kinds` and proves no other requirement"
bound = false

[[acceptance]]
text = "When the scenario's text changes the evidence falls back to bound and says why"
bound = false

[[acceptance]]
text = "A finding without `ticket`, `fixed` or `left` is SPEC001"
bound = false

[[acceptance]]
text = "`grimble check --fix` writes `seen.scenario` and `crunk check --fix` the digests of the views, only into a file that is new; afterwards nobody rewrites what a person saw"
bound = false

[[acceptance]]
text = "One session shows a requirement only together with the yes of a listed reviewer; where a ticket asks for it, that is the yes to `ticket:K`"
bound = false

[[acceptance]]
text = "`crunk schema` prints the schema of `design/observations/*.toml`, and the fixtures fit it"
bound = false
+++

One file per session under `design/observations/`. A requirement or goal about what a person understands may name it under `verified_by`.

Words: observed, seen, found.

Rules: SPEC001.

Decided in CK11 (docs/design/shared/open-points-2026-12/01-crunk.md#ck11). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key C22.

no-story: the story behind it is the decision page; this ticket builds one part of it.
