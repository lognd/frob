+++
id = "01M35RZYA5KB2HBN0V7R17789X"
title = "Prisma rows and the filter-after-fetch and cache SQL rules"
type = "task"
category = "todo"
priority = "low"
points = 3
parent = "01MAGAR7A1NF1GRHTX78MNW08H"
reporter = "human"
created = "2026-09-23T00:00:00Z"
updated = "2026-12-25T14:47:21Z"
aliases = ["T-5445"]
labels = ["v1-cluster:B2", "area:grimble", "triage:accepted", "milestone:0.538.0", "no-story"]
scope = ["src/frob/sql/_orm_rules.py"]

[[acceptance]]
text = "A Prisma loop fires SQL110"
bound = false
+++

Rows make Prisma calls `db.query` effects (N+1 is SQL110); write filter-after-fetch and repeated-query rules in GRL.

Why this text is new: N+1 is SQL110 over `Effect`; ORMs come in as rows, not Python walkers. Decided in D52,D59 (docs/design/shared/open-points-2026-12/03-language.md#d52, #d59). The old text stands in the history of this ticket.
