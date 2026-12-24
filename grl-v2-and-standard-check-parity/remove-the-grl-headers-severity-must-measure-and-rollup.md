+++
id = "01MADYTMJ7RNB3BWW7R6XC3ENS"
title = "Remove the GRL headers severity, must_measure and rollup"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAFWTG0Z0TQGK3SN8VW9HXGT"
reporter = "lognd"
created = "2026-12-22T04:05:51Z"
updated = "2026-12-24T23:42:11Z"
labels = ["standalone"]

[[acceptance]]
text = "Severity warn and advisory accepted and honored in findings, or headers removed from grammar and spec; spec section 7.0.6 matches behavior"
bound = false

[[acceptance]]
text = "`accept ... reason=budget` parks a rule that ran out of time, with `at=` and a date"
bound = false
+++

Standalone: GRL headers severity, must_measure and rollup are lowered to nothing and only severity error exists, so every GRL finding is an error
