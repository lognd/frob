+++
id = "01M7EXR4X8H44TET3PD47XN44N"
title = "Every check has one place: before landing, after landing, slow lane"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAGAR1Q8HHMK4RHBMC5F8954"
reporter = "lognd"
created = "2026-11-15T06:19:10Z"
updated = "2026-12-25T02:39:58Z"
labels = ["no-story"]

[[links]]
kind = "blocked-by"
target = "01MANH36FEW42SNTQT7R82EFWD"

[[acceptance]]
text = "A CI step without a place fails the test, and the table in build-test-ci.md is written from the same list"
bound = false
+++

Source: frob-audit2-repo.md F1/F2. Remedy: manifest mapping CI steps to land stages with a test for coverage. Files: ci.yml, frob.toml, new test.
