+++
id = "01MADZ3SHRASDMFHKCJHR1CP8Y"
title = "Detect hand-made moves and renames and suggest the frob refactor verb (REFAC001); settle verb names"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTJ2NCAX650MRVG86D4QQ"
reporter = "lognd"
created = "2026-12-22T04:10:51Z"
updated = "2026-12-23T18:35:06Z"
labels = ["standalone"]

[[acceptance]]
text = "Rule REFAC001 (warn) fires when git sees a rename (-M) or a dangling symref has a same-digest symbol elsewhere and the old path/symbol carried pins; message prints the exact frob refactor move or frob refactor rename command (symref form: refactor move SYMREF FILE); frob next offers it; fixture tests for file move, dir move, symbol rename, symbol move, and a non-pure move that must NOT suggest a pure carry; verb names settled in refactoring.md (move, rename, list; naming audit in verb-cohesion.md section 8); depends on the refactor impact to list rename ticket 01MADZCYQX3XSGCWZNV0AZK4WE"
bound = false
+++

Standalone: Owner asked for detection of hand-made moves/renames with a suggested frob refactor command, and a review of verb names; refactoring.md R6 only sketches it
