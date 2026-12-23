+++
id = "01M9ZQFH1ZBNJ8M63VA7R6ZJDE"
title = "Resolve callees in cargo-fuzz targets so the clock, env.read and ffi unresolved-edge accepts on fuzz targets can be deleted"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAGAR7A1NF1GRHTX78MNW08H"
reporter = "lognd"
created = "2026-12-16T15:28:05Z"
updated = "2026-12-23T04:31:33Z"
+++

Callees in cargo-fuzz targets (extract_file, scan, len, parse_spec) are resolved to gob-languages clock, gob-cli env.read and gob-fs ffi leaves by an unresolved receiver. Resolve fuzz-target callees. Verify: delete the clock, env.read and ffi accepts at fuzz/fuzz_targets/directives.rs and crunk_toml.rs in design/model.grmb and grimble check raises no CAP001 there.
