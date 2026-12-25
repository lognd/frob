+++
id = "01M7EXVKCN214BQEZC0QHY4VG1"
title = "grimble explain FAMILY lists the rules of a family; `grimble rule list` lists the rules in force"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAGAR0M8AB7HZV8EJHJJ1EHH"
reporter = "lognd"
created = "2026-11-15T06:21:03Z"
updated = "2026-12-25T14:41:08Z"
labels = ["no-story"]

[[acceptance]]
text = "grimble explain PLAN lists every PLAN rule with one line each"
bound = false

[[acceptance]]
text = "unknown name still errors with a hint"
bound = false
+++

Audit: ~/projects/frob-audit2-grimble.md L5. G explain PLAN errors and G rule list is unrecognized. Remedy: explain accepts a family prefix and lists its rules. Crate: crates/grimble.
