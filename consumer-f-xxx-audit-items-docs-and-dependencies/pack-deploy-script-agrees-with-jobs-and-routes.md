+++
id = "01M1WJMD4E88N4HS9XA9C8YK7E"
title = "Pack: deploy script agrees with jobs and routes"
type = "task"
category = "todo"
priority = "low"
points = 3
parent = "01M1WJMD174K541FJR85BEHX2T"
reporter = "agent"
created = "2026-09-07T00:00:00Z"
updated = "2026-12-25T14:44:42Z"
aliases = ["T-4238"]
labels = ["v1-cluster:B4", "triage:accepted", "no-story"]
scope = ["src/frob/gates"]

[[acceptance]]
text = "One firing and one clean fixture for each"
bound = false
+++

Images pulled are pushed by a job; a smoke URL does not hit a guarded `Entry`.

Why this text is new: A pack compares workflow and script files with `Entry` routes; not a frob gate. Decided in D28,D52 (docs/design/grimble/review-2026-12/01-decisions.md#d28; docs/design/shared/open-points-2026-12/03-language.md#d52). The old text stands in the history of this ticket.
