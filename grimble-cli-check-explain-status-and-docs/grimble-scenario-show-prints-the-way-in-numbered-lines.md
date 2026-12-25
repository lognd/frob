+++
id = "01M7EXVJN765SFPK7ZREK3NHXE"
title = "`grimble scenario show` prints the way in numbered lines"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAGAR0M8AB7HZV8EJHJJ1EHH"
reporter = "lognd"
created = "2026-11-15T06:21:02Z"
updated = "2026-12-25T14:41:08Z"
labels = ["no-story"]

[[acceptance]]
text = "grimble show NAME prints numbered prose without --prose"
bound = false
+++

Audit: ~/projects/frob-audit2-grimble.md L1. grimble show requires --prose; make it the default. File: crates/grimble/src/show_cmd.rs.
