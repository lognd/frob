+++
id = "01MA45A9AK7Y48T6X7KBT9JMYR"
title = "Argument-flow analysis in gob-symbols for opaque-value (option A): call-edge argument facts, argument-to-parameter binding, fixpoint callee sets, silent.rs wiring, negative tests"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 13
reporter = "lognd"
created = "2026-12-18T08:46:51Z"
updated = "2026-12-19T00:56:03Z"
labels = ["standalone"]

[[acceptance]]
text = "gob-symbols records call-edge argument facts, binds arguments to parameters, computes callee sets to a fixpoint, silent.rs consumes them to decide opaque-value for pub and cross-file callers, and negative tests pin forwarded parameters, trait objects, fn-pointer tables and callers outside the tree stay Unresolved"
bound = true
+++

Standalone: long-term option A of required-findings-review.md section 1d, filed not built
