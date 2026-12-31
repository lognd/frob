+++
id = "01MA6VZ6TP348W9FBQP9ATNHTF"
title = "DS11 follow-ups: empty token fails closed, stdio-only gate enforced in code"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MA5Z1600T0ZBZGRNV9S5901M"
reporter = "lognd"
created = "2026-12-19T10:01:14Z"
updated = "2026-12-31T21:34:20Z"

[[acceptance]]
text = "An empty GOB_SERVE_TOKEN makes grimble serve exit 2; the tokenless stdio gate cannot be driven over a caller-supplied transport; the env.read grant text names GOB_SERVE_TOKEN."
bound = true
+++
