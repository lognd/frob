+++
id = "01M9P03VJX0XKQMR6BP2DF1J4Z"
title = "grimble: Rust qualified-path call <std::process::Command>::new is not detected; a std::process glob import yields a spurious exit unresolved"
type = "bug"
category = "todo"
priority = "low"
points = 2
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T20:46:35Z"
updated = "2026-12-23T07:17:29Z"
labels = ["grimble", "redteam"]

[[acceptance]]
text = "<std::process::Command>::new(x).status() is process.spawn"
bound = false

[[acceptance]]
text = "use std::process::*; does not produce an exit unresolved on std::process itself"
bound = false
+++

Measured s26 in the shadowing scratch repo.
