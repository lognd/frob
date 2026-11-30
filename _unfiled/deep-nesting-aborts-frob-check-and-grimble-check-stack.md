+++
id = "01M8M9DVHTDQD0HC9G0BRDQX4J"
title = "Deep nesting aborts frob check and grimble check (stack overflow, tree-sitter assert)"
type = "bug"
category = "done"
outcome = "done"
priority = "high"
points = 5
reporter = "lognd"
created = "2026-11-29T18:35:09Z"
updated = "2026-11-30T06:25:40Z"
labels = ["no-story"]

[[acceptance]]
text = "Given a deeply nested hostile file when frob check or grimble check parses it then a finding is reported and the run does not abort"
bound = true
+++

Rust ~150 nested braces overflows the stack, markdown ~300 nested quotes trips tree-sitter parser.c:409, YAML 500 deep crashes; exit 127, no finding. Parse on a larger stack, cap nesting before parsing, report READ001. Also grimble check scales badly (4000 nodes 29s). (no parent story: found by the 2026-11 release audit, audit 15.)
