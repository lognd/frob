+++
id = "01MBAZMRBQSVVDSN8Y082BGMNS"
title = "QZ5: quantity types in declarations - [U], [U]<KIND>, UNIT016, std pack declares delay and period"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MBAEB9VSEAHMJ90SD19J3AR0"
reporter = "lognd"
created = "2027-01-02T10:38:05Z"
updated = "2027-01-02T10:38:05Z"

[[acceptance]]
text = "Given declare attr d: [s]<u32>, when the model is checked, then UNIT016 fires with the fix [s]; given [s] and [ms] declared, then they are one type; given declare attr d: s, then MDL000 names [s]; given the std pack, then delay and period are declared and the [[attr]] rows are gone"
bound = false
+++
