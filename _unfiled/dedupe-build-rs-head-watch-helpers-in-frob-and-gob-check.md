+++
id = "01M9KWY999QE8QE6Q630V1YTEE"
title = "Dedupe build.rs head-watch helpers in frob and gob-check"
type = "chore"
category = "todo"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-12T01:12:38Z"
updated = "2026-12-12T01:12:38Z"
+++

crates/frob/build.rs and crates/gob-check/build.rs define near-identical command helper and watch_head. Build scripts cannot share crate code; options are a path include or a tiny build-helper crate.
