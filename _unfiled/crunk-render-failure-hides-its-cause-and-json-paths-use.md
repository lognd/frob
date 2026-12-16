+++
id = "01M8MRHDRC3GWTHGQ8SP44RD9H"
title = "crunk render failure hides its cause and JSON paths use backslashes"
type = "bug"
category = "done"
outcome = "wont-fix"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-11-29T22:59:15Z"
updated = "2026-12-16T15:06:16Z"
labels = ["no-story"]

[[acceptance]]
text = "Given a render failure, when run with --json, then ok is false and error holds the first cause."
bound = false
+++

Carry the first error in error/message with ok:false and show the cause in text; normalise path separators to / in JSON. No story: audit-driven bug fix of existing crunk behaviour.
