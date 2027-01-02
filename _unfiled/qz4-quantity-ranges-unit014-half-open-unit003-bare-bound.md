+++
id = "01MBAVT30616ZRD5Y13CF0NG4X"
title = "QZ4: quantity ranges - UNIT014 half-open, UNIT003 bare bound, UNIT012 prefix case"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MBAEB9VSEAHMJ90SD19J3AR0"
reporter = "lognd"
created = "2027-01-02T09:31:05Z"
updated = "2027-01-02T09:31:05Z"

[[acceptance]]
text = "Given a [s] attr declared in 0ms..500ms, when the model is checked, then UNIT014 fires with the ..= fix; given [s] in 0..=500ms then UNIT003 fires at 0; given [s] in 1ms..=5Ms then UNIT012 fires; given int in 0..8 then 7 fits and 8 is refused"
bound = false
+++
