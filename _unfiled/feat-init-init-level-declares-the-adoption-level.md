+++
id = "01MADE8JC5B31NJWBWS34NMNEN"
title = "feat(init): init --level declares the adoption level"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PT7PQM98J6R0K2MVTJABQ"
reporter = "lognd"
created = "2026-12-21T23:16:21Z"
updated = "2026-12-22T22:12:47Z"
labels = ["standalone"]

[[acceptance]]
text = "frob init --level N writes [adoption] level, raises never lowers, refuses levels above the evaluable maximum, names frob check next, is in --help and the ratchet tutorial"
bound = false
+++

Standalone: Adoption ladder AD5 leftover: init has no way to declare the [adoption] level, so a new repo cannot opt in
