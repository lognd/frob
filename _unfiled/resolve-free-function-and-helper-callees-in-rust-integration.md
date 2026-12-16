+++
id = "01M9ZQFE4W7ARMQ5GY8JAYV8YV"
title = "Resolve free-function and helper callees in Rust integration tests so the ffi, rng and stdio.write unresolved-edge accepts on test files can be deleted"
type = "task"
category = "todo"
priority = "medium"
points = 5
reporter = "lognd"
created = "2026-12-16T15:28:01Z"
updated = "2026-12-16T16:32:04Z"
+++

Free-function and helper callees in Rust integration tests (run, observe, judge, fixture, load, ok) are resolved to gob-fs, gob-time and gob-cli effect leaves by an unresolved receiver. Resolve helper callees through the binder. Verify: delete the ffi, rng and stdio.write accepts at crunk-spec, crunk, frob-release and grimble-ci test files in design/model.grmb and grimble check raises no CAP001 there.
