+++
id = "01M65SN5QPZ3G7NGQHRDWAZN8N"
title = "CAP: Rust local glob imports do not resolve bare names"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-10-30T06:58:46Z"
updated = "2026-12-23T07:57:51Z"
scope = ["crates/grimble-bind/**", "crates/gob-symbols/**"]
+++

found while working ~D37NDVN: use w::*; Cmd::new() is only unproven, not resolved.
