+++
id = "01MA4TXTQB0WATVR8FBNFACGZQ"
title = "frob land throughput: cache check:base-findings per base sha, refuse duplicate waiting lands (E-LAND-ALREADY-WAITING), document frob train vs serial land"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
reporter = "lognd"
created = "2026-12-18T15:04:31Z"
updated = "2026-12-19T00:51:01Z"
labels = ["standalone"]

[[acceptance]]
text = "base findings are reused when the base sha is unchanged or equals the previous land's head; a second land for a waiting ticket refuses with E-LAND-ALREADY-WAITING; a doc page says when a train batches, and how it composes with --override-base-ci and leases"
bound = true
+++

Standalone: lithos friction note 2026-12-18: lands serial, 172 s base findings recomputed each land
