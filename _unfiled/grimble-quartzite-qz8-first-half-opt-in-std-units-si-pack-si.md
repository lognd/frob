+++
id = "01MBBCHND9ZSG5HWNHEYZXQ6KF"
title = "grimble quartzite QZ8 first half: opt-in std.units.si pack (SI rows, Hz, baud, K, degC offset) and UNIT015 for log units"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MBAEB9VSEAHMJ90SD19J3AR0"
reporter = "lognd"
created = "2027-01-02T14:23:35Z"
updated = "2027-01-02T14:23:35Z"
labels = ["no-story"]

[[acceptance]]
text = "Given a model with no std.units.si pack, when it writes 5Hz, then UNIT001 is raised; given the pack is declared, 5Hz and 115200baud resolve and a baud value in a Hz slot is UNIT011"
bound = false

[[acceptance]]
text = "Given a log symbol such as 3dB or -20dBm written as an attr value, when the model is checked, then UNIT015 is raised in here/wants/got/fix/see form, with or without the pack"
bound = false

[[acceptance]]
text = "Given the pack and 80degC, when compared against 353.15K the offset is applied exactly; kind_op gives temperature minus temperature as delta and temperature plus delta as temperature"
bound = false
+++
