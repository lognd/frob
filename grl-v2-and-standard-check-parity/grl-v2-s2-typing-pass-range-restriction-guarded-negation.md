+++
id = "01MADZGYMN8ZWVKEMBYS4K8FAA"
title = "GRL v2 S2: typing pass (range restriction, guarded negation, stratification, cost class, width cap)"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTG0Z0TQGK3SN8VW9HXGT"
reporter = "lognd"
created = "2026-12-22T04:18:02Z"
updated = "2026-12-23T18:35:06Z"
labels = ["standalone"]

[[acceptance]]
text = "frob rejects unanchored negation, or-branches binding different variables, unbound variables, recursion or negative cycles through let/table/aggregate with the cycle path, and width above the pack cap 4; cost class C0-C4 shown in rule words; one golden test per code GRL021-025"
bound = false
+++

Standalone: GRL v2 design (docs/design/shared/grl-v2, branch design/grl-v2) roadmap slice S2: typing pass makes unsafe rules load-time errors
