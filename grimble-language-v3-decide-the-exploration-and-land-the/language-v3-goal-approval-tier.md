+++
id = "01MA301M5BKWA2GTTJZEXZKF1W"
title = "language v3: goal approval tier"
type = "task"
category = "todo"
priority = "medium"
parent = "01MA2YRZBT87P5XFCVEWKG0SQ7"
reporter = "lognd"
created = "2026-12-17T21:55:29Z"
updated = "2026-12-17T21:55:29Z"

[[links]]
kind = "blocked-by"
target = "01M9XEZ8TM4X1Z6YS5S2M48WSH"

[[acceptance]]
text = "A short design note defines the goal fingerprint (what content change invalidates a goal approval) and is reviewed"
bound = false

[[acceptance]]
text = "Goal 'approval TIER;' parses, formats and is checked against the live approval row from the independent-approval model; a stale fingerprint makes it not live"
bound = false

[[acceptance]]
text = "Rule page and fixtures cover live, stale-fingerprint and self-approved cases"
bound = false
+++

Owner decision row 11: goal 'approval' is SKIPPED until the independent-approval slices land. Depends on: independent-approval slices (design: docs/design/grimble/independent-approval.md section 10, slices A0-A6; existing tickets: A0-A1 01M9XEZ8TM4X1Z6YS5S2M48WSH, reviewer-agent approvals 01MA0G55T476Y9B63SQ63D9BSC; slices A2-A6 have NO ticket yet, A4 'tiers on real subjects' is the one this needs) and on a goal fingerprint design (what a goal approval pins: text, bounds, survives). Do not start before those exist.
