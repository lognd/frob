+++
id = "01MA2YTN2G422NYZD1FHQQGZ4M"
title = "best-practices gap: concurrency: wire race.rs into grimble check so shared mutable state without a declared discipline is flagged"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2YS9EW765XG9NXNDTXZY7J"
reporter = "lognd"
created = "2026-12-17T21:34:12Z"
updated = "2026-12-25T14:46:22Z"

[[acceptance]]
text = "grimble check reports shared mutable state that has no declared discipline"
bound = false

[[acceptance]]
text = "Each new rule has its page, one fixture that fires and one that stays silent, and a message that says what to write"
bound = false
+++

Source docs/design/grimble/best-practices-survey.md section 6 (ranked top ten gaps); branch design/best-practices-survey.
