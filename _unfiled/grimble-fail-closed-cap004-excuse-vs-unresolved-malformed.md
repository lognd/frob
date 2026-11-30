+++
id = "01M8NH6RNTJDFY1CYFR53T9873"
title = "grimble: fail closed (CAP004 excuse vs Unresolved, malformed until/profile, unparseable ledger)"
type = "bug"
category = "todo"
priority = "high"
points = 2
reporter = "lognd"
created = "2026-11-30T06:10:20Z"
updated = "2026-11-30T10:00:54Z"

[[acceptance]]
text = "An excused Unresolved CAP004 use below trusted still gates"
bound = false

[[acceptance]]
text = "A malformed grant until or profile grants nothing"
bound = false

[[acceptance]]
text = "An unparseable grimble.toml does not switch the ledger requirement off"
bound = false
+++
