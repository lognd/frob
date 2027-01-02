+++
id = "01MBB1R48WJMPXHWKA3TKQC9J0"
title = "QZ6: UNIT010 (count-base-only dimension mismatch) and UNIT011 (declared kind mismatch)"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MBAEB9VSEAHMJ90SD19J3AR0"
reporter = "lognd"
created = "2027-01-02T11:14:53Z"
updated = "2027-01-02T11:14:53Z"

[[acceptance]]
text = "Given declare attr r: [req/s] and attr r = 200[msg/s], when the model is checked, then UNIT010 fires in here/wants/got/fix/see form and names a same-dimension flow if the model has one; given 5MiB against [s], then it stays UNIT002; given declare attr t: [s]<instant> and attr t = 5s, then UNIT011 fires; given [s]<duration> and 5s, then it is clean"
bound = false
+++
