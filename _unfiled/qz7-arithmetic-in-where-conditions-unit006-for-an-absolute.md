+++
id = "01MBB4N4VCXQ86QY72GREHKBSY"
title = "QZ7: arithmetic in where conditions, UNIT006 for an absolute in + - * /, and kind_op through expressions"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MBAEB9VSEAHMJ90SD19J3AR0"
reporter = "lognd"
created = "2027-01-02T12:05:41Z"
updated = "2027-01-02T12:05:41Z"

[[acceptance]]
text = "Given a where claim with attr ends of A - attr starts of A > 30d over date attrs, when the model is checked, then it is clean and members are decided exactly (date - date is a duration); given attr ends of A + attr starts of A > 30d, then UNIT006 fires in here/wants/got/fix/see form; given 2 * attr starts of A, then UNIT006 fires; given a duration plus a size, then UNIT002"
bound = false
+++
