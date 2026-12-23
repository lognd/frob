+++
id = "01MA5KJZNKWY8V79RNCWAAFRKG"
title = "A3a-2: review runner, export, verdict store, [review] config"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAGAR67NSPJH9BMN0FYNVP8Y"
reporter = "lognd"
created = "2026-12-18T22:15:30Z"
updated = "2026-12-23T04:08:24Z"
labels = ["standalone"]

[[acceptance]]
text = "frob ack --review/--reviewer/--verdict launches the configured [review] runner from the base ref, judges one strict verdict, writes a row (reviewer, reviewed=subject digest, verdict digest) and the content-addressed verdict only on Approved; no runner gives E-REVIEW-NO-RUNNER"
bound = false
+++

Standalone: Independent approval slice A3a-2: the review runner (docs/design/grimble/independent-approval.md 12.3)
