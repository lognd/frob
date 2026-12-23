+++
id = "01M8MZY7M1YC3AKXFA5F5DFKHP"
title = "Grimble fresh audit pass: hostile include paths, grants-file bounds, env_level per-use line scan"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-11-30T01:08:34Z"
updated = "2026-12-23T06:55:06Z"
labels = ["no-story"]
+++

No-story reason: internal audit follow-up, no user-facing story. Not yet done: audit grimble-model include normalisation against hostile .grmb paths, memory/time bounds for a hostile grants file, and the src.lines().nth(n) per-use scan in grimble-bind caps.rs env_level (quadratic on big files). Also: tests that use until=2035-01-01 will rot after 2035 (ceiling is 3650 days).
