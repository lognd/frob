+++
id = "01MBAGQFYMXX6WD8404GM1R757"
title = "profile job: budgets fail on a slow runner (run 53254342853 was 45% slower than 53248703822 on every command)"
type = "task"
category = "todo"
priority = "medium"
points = 3
reporter = "lognd"
created = "2027-01-02T06:17:26Z"
updated = "2027-01-02T06:17:26Z"
labels = ["no-story", "standalone"]

[[acceptance]]
text = "Given two staging runs of the same tree when their profile timings differ by runner speed then the gate compares against a same-run calibration or a tolerance recorded with the reason, not a fixed wall-clock budget alone"
bound = false
+++

Standalone: CI profile-job variance is cross-cutting infra, no single story
