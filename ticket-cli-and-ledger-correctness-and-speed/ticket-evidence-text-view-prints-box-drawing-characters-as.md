+++
id = "01M9NNED974RBH8V4ZRWVK3767"
title = 'ticket evidence text view prints box-drawing characters as literal \u{2500} escapes'
type = "bug"
category = "todo"
priority = "medium"
points = 1
parent = "01MAGAR2V3A5G3QWXKEM4AGEYB"
reporter = "lognd"
created = "2026-12-12T17:40:06Z"
updated = "2026-12-23T02:24:19Z"
+++

Scratch project: frob test then frob ticket evidence list --text (and evidence add --text) print the nextest inline output with rows of the literal text \u{2500}\u{2500}... instead of the characters. A Debug-escaped string reaches the text view. Pilot 2026-12g finding 3.
