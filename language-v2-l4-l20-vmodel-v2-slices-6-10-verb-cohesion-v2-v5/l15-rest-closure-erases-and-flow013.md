+++
id = "01MA7EE2T7SXFP40FYB4CKTWQG"
title = "L15 rest closure, erases and FLOW013"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2PT6WWD7NS2KGW2ARP70E1"
reporter = "lognd"
created = "2026-12-19T15:23:55Z"
updated = "2026-12-25T01:28:27Z"
labels = ["standalone"]

[[links]]
kind = "blocks"
target = "01MACRJ7C10GMSW16V2DVHQGQF"

[[links]]
kind = "blocks"
target = "01MACVB571YM1F9SA4MYJS39PD"

[[acceptance]]
text = "A scenario may write erases LABEL everywhere within Q; FLOW013 flow-rest-unanswered fires no-erasure when Pii rests with no erases, and no-delete or external-unacknowledged per resting node when it does; a declassify boundary removes the node from the closure; grimble explain rest prints each resting node"
bound = false

[[acceptance]]
text = "From the older slice ticket ~347FDQ4: DG bank rows 4 and 5"
bound = false

[[acceptance]]
text = "From the older slice ticket ~347FDQ4: A `declassify` boundary removes the node from the closure"
bound = false

[[acceptance]]
text = "From the older slice ticket ~347FDQ4: Deleting `erases` gives `no-erasure`"
bound = false
+++

Standalone: language slice L15
