+++
id = "01M1WJMD4NCQE6YN00KZHB0RTE"
title = "Rule: a net.connect grant states a timeout"
type = "task"
category = "todo"
priority = "low"
points = 3
parent = "01M1WJMD174K541FJR85BEHX2T"
reporter = "agent"
created = "2026-09-07T00:00:00Z"
updated = "2026-12-25T14:48:46Z"
aliases = ["T-4245"]
labels = ["v1-cluster:B3d", "triage:accepted", "no-story"]
scope = ["src/frob/strata"]

[[acceptance]]
text = "A grant without timeout fires, with one it is clean"
bound = false
+++

GRL over `Grant` net.connect: `forbid no g.timeout`.

Why this text is new: D50 writes this rule over `Grant` (NET001); strata and REL wording are old. Decided in D50,D20,D52 (docs/design/shared/open-points-2026-12/03-language.md#d50, #d52; docs/design/grimble/review-2026-12/01-decisions.md#d20). The old text stands in the history of this ticket.
