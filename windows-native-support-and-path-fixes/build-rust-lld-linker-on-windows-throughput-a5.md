+++
id = "01MA66NZCT8VCCSF32VA6JDXAX"
title = "Build: rust-lld linker on Windows (throughput a5)"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAGAQZFNWGHSB59THDR503PW"
reporter = "lognd"
created = "2026-12-19T03:49:11Z"
updated = "2026-12-23T04:00:02Z"
labels = ["standalone"]

[[acceptance]]
text = "rust-lld linker configured for windows msvc in .cargo/config.toml with measured cold nextest --no-run before and after, reverted if not faster"
bound = false
+++

Standalone: throughput plan docs/design/shared/throughput.md a5
