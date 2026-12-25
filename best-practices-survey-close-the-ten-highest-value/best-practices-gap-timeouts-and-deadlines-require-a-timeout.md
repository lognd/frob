+++
id = "01MA2YTM5609M43WDFHRBFF5XT"
title = "best-practices gap: timeouts and deadlines: require a timeout/deadline on every outbound call and propagate the inbound deadline"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2YS9EW765XG9NXNDTXZY7J"
reporter = "lognd"
created = "2026-12-17T21:34:11Z"
updated = "2026-12-25T14:47:25Z"

[[acceptance]]
text = "An outbound call without a timeout is reported, and a timeout that cannot be read is Unresolved"
bound = false

[[acceptance]]
text = "A call that does not pass the inbound deadline on is reported"
bound = false

[[acceptance]]
text = "Each new rule has its page, one fixture that fires and one that stays silent, and a message that says what to write"
bound = false
+++

Source docs/design/grimble/best-practices-survey.md section 6 (ranked top ten gaps); branch design/best-practices-survey.
