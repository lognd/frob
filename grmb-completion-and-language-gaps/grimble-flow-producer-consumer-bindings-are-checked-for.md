+++
id = "01M9NKGJRJD3G44VRWWR384SRC"
title = "grimble: flow producer/consumer bindings are checked for symbol existence only, not for a real call or data relation or direction"
type = "task"
category = "done"
outcome = "wont-fix"
priority = "medium"
points = 5
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-12T17:06:20Z"
updated = "2026-12-25T01:23:33Z"
persona = "the grimble model author"
capability = "see that a declared flow producer or consumer really calls or moves data in the declared direction"
outcome_text = "a flow binding to a symbol that only exists is not read as a real flow"

[[acceptance]]
text = "Given a flow whose producer symbol exists but never calls or feeds the consumer When grimble check runs Then it reports the binding as unverified"
bound = false

[[acceptance]]
text = "Given a flow whose producer and consumer are bound in the wrong direction When grimble check runs Then it reports the reversed direction"
bound = false
+++
