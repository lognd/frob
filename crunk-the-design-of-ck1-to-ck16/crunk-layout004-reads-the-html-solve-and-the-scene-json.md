+++
id = "01M7EXSFWBE6NF7KTA3R2C2421"
title = "crunk: LAYOUT004 reads the HTML solve and the .scene.json solver goes"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01M7ETKAPM2000N80NA0W5NAM5"
reporter = "lognd"
created = "2026-11-15T06:19:54Z"
updated = "2026-12-25T14:47:22Z"
idempotency_key = "crunkplan-f7c6e6b1ad54"
labels = ["no-story"]

[[acceptance]]
text = "No rule reads .scene.json and each of the three rules has a test on an HTML drawing"
bound = false
+++

LAYOUT003 and LAYOUT005 already read the crunk-layout solve of HTML files; LAYOUT004 still reads only the old .scene.json mini-solver. Make all three judge only the drawings (design/drawings/, CK2), take the safe edge from the device in design/brief.toml (CK6), and delete crunk-ingest::scene::solve_scene. Code: crates/crunk-rules/src/scene_files.rs, crates/crunk-ingest/src/scene/solve.rs.

Why this text is new: LAYOUT003 and LAYOUT005 already read the HTML solve, and scenes become drawings (CK2). Decided in docs/design/shared/open-points-2026-12/01-crunk.md. The old text stands in the history of this ticket.
