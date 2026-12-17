+++
id = "01M9G9TGCR6ATKNGXNBYJZEH8P"
title = "frob doctor should probe node, vitest and jest so a TypeScript repository sees its test runners"
type = "task"
category = "done"
outcome = "fixed"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-10T15:40:48Z"
updated = "2026-12-17T18:59:41Z"
labels = ["no-criteria"]
+++

doctor probes node, vitest and jest (node_modules/.bin first, then PATH) and prints an install remedy for a declared runner or missing node. Files: crates/frob/src/doctor_js.rs.
