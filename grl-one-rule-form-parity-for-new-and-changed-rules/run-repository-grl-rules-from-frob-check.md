+++
id = "01MADYTKXNB3PQKJ5SWC9FK5ZW"
title = "Run repository GRL rules from frob check"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MAFWTG0Z0TQGK3SN8VW9HXGT"
reporter = "lognd"
created = "2026-12-22T04:05:50Z"
updated = "2026-12-31T21:44:22Z"
labels = ["standalone"]

[[acceptance]]
text = "frob check runs rules/*.grl in a repository as rules and reports findings, or the decision to not do so is documented in the spec"
bound = true
+++

Standalone: Only grimble and crunk execute project rules/*.grl; frob-check only runs GRL016 examples
