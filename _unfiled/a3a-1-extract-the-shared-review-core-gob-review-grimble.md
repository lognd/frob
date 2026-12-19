+++
id = "01MA5JVHJQ807ZJ4Y8KKPKAMBM"
title = "A3a-1: extract the shared review core (gob-review), grimble reads the reviewer list at the base ref"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-18T22:02:42Z"
updated = "2026-12-19T01:26:33Z"
labels = ["standalone"]

[[acceptance]]
text = "One shared core (gob_lock::review pure checks, new gob-review crate for base-ref policy and authors); frob-ack and grimble call it; grimble reads the list at the base ref; existing review tests unchanged and parity tests added"
bound = true
+++

Standalone: Slice A3a-1 of independent approval: the reviewer checks are written twice (frob-ack and grimble) and disagree on where the reviewer list is read from
