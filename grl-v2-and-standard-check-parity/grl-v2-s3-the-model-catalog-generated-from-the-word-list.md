+++
id = "01MADZGZ7EYNRTHZTZS53R1R5B"
title = "GRL v2 S3: the model catalog, generated from the word list"
type = "task"
category = "todo"
priority = "medium"
points = 8
parent = "01MAFWTG0Z0TQGK3SN8VW9HXGT"
reporter = "lognd"
created = "2026-12-22T04:18:02Z"
updated = "2026-12-24T23:47:58Z"
labels = ["standalone"]

[[links]]
kind = "blocks"
target = "01MADZH0DDF0C730P6CCEQCNSF"

[[links]]
kind = "blocks"
target = "01MAN77AK3YWHZGSHKXQAB910Z"

[[acceptance]]
text = "Node, Unit, Artifact, Flow, Requirement, Trace, Evidence relations are typed side relations shared with the Rust checkers via common structs, usable inside quantifiers and counts; SYS001 and VMOD001 expressed as GRL and passing their mdtest cases; coordinates with audit tickets 01MADYTK8PXCMRECGB0WGDSH79"
bound = false

[[acceptance]]
text = "A rule file states `catalog N`; a removed word names its replacement"
bound = false

[[acceptance]]
text = "A test fails when a model word is neither mapped nor listed as `not for rules, because ...`"
bound = false

[[acceptance]]
text = "`Confidential` is gone from the rule language"
bound = false
+++

Standalone: GRL v2 design (docs/design/shared/grl-v2, branch design/grl-v2) roadmap slice S3: model catalog relations for grimble families
