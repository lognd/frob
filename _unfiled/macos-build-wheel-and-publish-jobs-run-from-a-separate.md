+++
id = "01MAMDVMXA0BKA27CTNHWHVEGK"
title = "macOS build, wheel and publish jobs run from a separate workflow_run workflow so they never mark ci or release red"
type = "task"
category = "todo"
priority = "medium"
points = 5
reporter = "lognd"
created = "2026-12-24T16:23:58Z"
updated = "2026-12-24T16:23:58Z"
labels = ["standalone"]

[[acceptance]]
text = "macos.yml runs after ci succeeds on experimental and on release start; ci.yml and release.yml carry no macOS job; tests and docs updated"
bound = false
+++

Standalone: CI/CD speed structural work, owner directive
