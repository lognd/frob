+++
id = "01M3AXSDA8T1ZHYV67NTAY990V"
title = "Pack: liveness without readiness probe"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M3AXSD8AD5W7ECRJX8VGNKVM"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:47:49Z"
aliases = ["T-6472"]
labels = ["v1-cluster:B1", "area:grimble", "triage:accepted", "milestone:0.538.0", "no-story"]
scope = ["src/frob/sysdesign/_horizontal.py", "tests/fixtures/sysdesign/sysdesign406/**"]

[[links]]
kind = "blocked-by"
target = "01M3AXSD7TTVWH9XEP3NH163QX"

[[acceptance]]
text = "Fires on liveness only"
bound = false
+++

GRL rule over manifest `Key`s for one probe without the other; a business-looking probe path is a `hint`.

Why this text is new: Pack rule over Keys; judging a probe path by its name is a guess. Decided in D28,D52,D54 (docs/design/grimble/review-2026-12/01-decisions.md#d28; docs/design/shared/open-points-2026-12/03-language.md#d52, #d54). The old text stands in the history of this ticket.
