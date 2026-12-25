+++
id = "01M625YHF7Z9JYN8VPGG4AHG0P"
title = "The rules on answers and pages of a server move to grimble"
type = "task"
category = "todo"
priority = "low"
points = 8
parent = "01M61MHM8ER57BA9VVKXDTE2G7"
reporter = "lognd"
created = "2026-10-28T21:16:38Z"
updated = "2026-12-25T14:46:04Z"
idempotency_key = "org-R7"
labels = ["no-story"]
scope = ["crates/gob-rules/**"]

[[acceptance]]
text = "No rule named WEBPERF201 to WEBPERF204 is left; ROUTE108, ROUTE109 and SQL108 each fire on their own example"
bound = false

[[acceptance]]
text = "UNITY rules run in grimble and in no other program"
bound = false
+++

UNITY goes to grimble; what WEBPERF says about markup stays with crunk. WEBPERF201 becomes ROUTE108, WEBPERF204 becomes ROUTE109, WEBPERF202 and WEBPERF203 go into the hint SQL108 (L17 (~YWJN5RY)).

Why this text is new: Names are decided (small point 3); no old names resolve. Decided in small point 3 of docs/design/shared/open-points-2026-12/04-frob.md#small. The old text stands in the history of this ticket.
