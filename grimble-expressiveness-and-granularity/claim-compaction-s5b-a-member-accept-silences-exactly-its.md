+++
id = "01MB9N5HT87Y0KBT2XFQ21BWS3"
title = "Claim compaction S5b: a member accept silences exactly its own finding (finding anchor in the exception cover)"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01M5XNHDQCQBE228DR8FZ3G6WK"
reporter = "lognd"
created = "2027-01-01T22:15:47Z"
updated = "2027-01-01T22:15:47Z"

[[acceptance]]
text = "Given an accept on C[X, Y] of a where claim, when the check runs, then only the finding for that pair is silenced and the other members still report."
bound = false
+++

S5 (02b8f20533e) parses and checks 'accept RULE on C[X, Y]' but model_view.rs binds nothing for it because exceptions match by span and every member finding shares the claim span. Put the finding anchor into the exception cover (BoundException in gob-rules, used by frob-obligations). Accept-machinery change: needs a separate reviewer. See docs/design/grimble/claim-compaction.md S5 and Q6.
