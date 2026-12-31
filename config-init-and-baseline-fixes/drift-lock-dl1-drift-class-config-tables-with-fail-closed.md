+++
id = "01MA5ASDW5WPBAA7DB6J851AJM"
title = "Drift-lock DL1: [drift.<class>] config tables with fail-closed validation"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MAGAR67NSPJH9BMN0FYNVP8Y"
reporter = "lognd"
created = "2026-12-18T19:41:44Z"
updated = "2026-12-31T21:51:17Z"
labels = ["standalone"]

[[acceptance]]
text = "frob.toml [drift.doc-code|doc-doc|tutorial|generated-pin] parse and validate; unknown class, unknown tier, bad durations, warn_after >= error_after and a tier that lowers a class below its floor are config errors; schema and reference docs regenerated; tests cover each refusal"
bound = true
+++

Standalone: Drift-lock-v2 slice DL1 (config half): [drift.<class>] tables with tier, severity, warn_after, error_after; unknown class or tier fails closed
