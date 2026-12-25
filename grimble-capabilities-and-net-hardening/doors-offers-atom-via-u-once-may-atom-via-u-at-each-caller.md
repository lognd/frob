+++
id = "01M9NNE5SKG5C7FYQZKXQQ2X31"
title = "Doors: `offers ATOM via U` once, `may ATOM via U` at each caller"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T17:39:58Z"
updated = "2026-12-25T14:48:28Z"

[[links]]
kind = "blocks"
target = "01MAN77AK3YWHZGSHKXQAB910Z"

[[acceptance]]
text = "A door declares every permission used behind it; a missing one is a finding"
bound = false

[[acceptance]]
text = "A door names functions, never `**`, and adds to a declared `surface`"
bound = false

[[acceptance]]
text = "`explain` and approvals show the door's effects at every caller"
bound = false

[[acceptance]]
text = "The 34 rows under design/caps/ that say `reached through` are doors"
bound = false

[[acceptance]]
text = "With `may C via S` a call to S needs no `may C` of its own; the same effect reached without S stays CAP001 (test)"
bound = false
+++
