+++
id = "01MAG7RDCPDZH8V03AJW4H2Z2Y"
title = "Add the META001 lint blocking weak-evidence gates"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAG7PFHP65E2X5GP4C6BX3FY"
reporter = "lognd"
created = "2026-12-23T01:20:24Z"
updated = "2026-12-23T01:20:24Z"

[[acceptance]]
text = "Given a rule with grade below B declared as error or gate, when the crunk-rules tests run, then META001 fails; and a rule page without metadata also fails."
bound = false
+++

M1. Depends on W1. See docs/design/crunk/research/synthesis.md sections 4 and 6; section 6 wins where it disagrees with a catalogue row.
