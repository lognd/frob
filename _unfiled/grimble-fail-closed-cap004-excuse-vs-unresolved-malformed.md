+++
id = "01M8NH6RNTJDFY1CYFR53T9873"
title = "grimble: fail closed (CAP004 excuse vs Unresolved, malformed until/profile, unparseable ledger)"
type = "bug"
category = "done"
outcome = "done"
priority = "high"
points = 2
reporter = "lognd"
created = "2026-11-30T06:10:20Z"
updated = "2026-11-30T10:05:38Z"

[[acceptance]]
text = "An excused Unresolved CAP004 use below trusted still gates"
bound = true

[[acceptance]]
text = "A malformed grant until or profile grants nothing"
bound = true

[[acceptance]]
text = "An unparseable grimble.toml does not switch the ledger requirement off"
bound = true
+++
