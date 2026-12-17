+++
id = "01M96J7ETJBNZENGC75W704TAX"
title = "crunk: write SARIF output for CI code-scanning (no product emits SARIF; only gob-check reads it)"
type = "task"
category = "done"
outcome = "duplicate"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-06T20:55:16Z"
updated = "2026-12-17T19:12:12Z"
labels = ["no-criteria"]

[[links]]
kind = "duplicates"
target = "01M9BTV9YGN82RCRFXPWPYY6HN"
+++

From audit-18 crunk-pilot. Add a sarif view to the crunk check envelope (and ideally to gob-cli so frob/grimble share it). Today gob-check/sarif.rs only reads SARIF.
