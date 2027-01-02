+++
id = "01MBASZ4RBR62CH1JV30BG3Z5F"
title = "Claims: dotted subject after never (never A.B flows to C) parses as a capability atom, MDL000"
type = "task"
category = "todo"
priority = "medium"
points = 2
reporter = "lognd"
created = "2027-01-02T08:58:54Z"
updated = "2027-01-02T08:58:54Z"
labels = ["no-story", "standalone"]

[[acceptance]]
text = "Given a claim 'never A.B flows to C.D' outside a namespace when grimble parses it then it is read as a dotted subject (or fails with a here/wants/got/fix error naming the namespace form), never as a capability atom with MDL000 'expected uses'"
bound = false
+++

Standalone: reported by lithos migration
