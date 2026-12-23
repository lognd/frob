+++
id = "01M6MFRWJGMN6WET238F1MVNZW"
title = "Port COV001 hand-rolled May/poison logic onto gob-ir RuleProgram"
type = "task"
category = "todo"
priority = "medium"
points = 8
parent = "01MA2PTBG4GWBS2AMWM0FKXJZT"
reporter = "lognd"
created = "2026-11-04T23:54:39Z"
updated = "2026-12-23T07:35:07Z"
labels = ["no-story"]
scope = ["crates/frob-obligations/src/cov.rs"]
+++

Split from ~C3AMTNM (testing.md 7): COV001 is hand-rolled in cov.rs and RuleProgram has no shipped user. Port onto the shared evaluator and delete the hand-rolled path; polarity_conformance.rs must stay green.
