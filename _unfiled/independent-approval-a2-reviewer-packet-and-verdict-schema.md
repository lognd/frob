+++
id = "01MA595M7KNSDR49R189W73VS1"
title = "independent approval A2: reviewer packet and verdict schema with a scripted fake reviewer"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-18T19:13:27Z"
updated = "2026-12-19T00:24:58Z"
labels = ["standalone"]

[[acceptance]]
text = "A pure gob-lock module builds a deterministic packet digest, renders author text only inside a quoted field, parses a strict verdict, and judges it fail-closed: wrong cite or probe voids, cannot-tell escalates, never approves without every check"
bound = true
+++

Standalone: Independent approval slice A2 is the first unbuilt one (A0 model and A1 human path shipped); the reviewer packet and verdict schema is the base of the reviewer runner
