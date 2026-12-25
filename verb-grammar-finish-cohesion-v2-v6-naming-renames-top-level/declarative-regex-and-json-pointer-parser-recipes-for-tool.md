+++
id = "01M7EXT8ADBQS8RFVJBZ2AVC7A"
title = "Declarative regex and JSON-pointer parser recipes for tool stages"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAFZ4E1R8GHF1WN3K9WVJV9T"
reporter = "lognd"
created = "2026-11-15T06:20:18Z"
updated = "2026-12-25T14:48:44Z"
idempotency_key = "static-research-k7"
labels = ["no-story"]

[[acceptance]]
text = "A stage with parser=regex and named groups parses a text fixture into findings with path/line/col/code"
bound = false

[[acceptance]]
text = "A stage with parser=json-path maps an array of objects to findings via pointers"
bound = false

[[acceptance]]
text = "Malformed pattern or missing group is a config error, not a panic"
bound = false
+++

Source: ~/projects/frob-research-static-analysis.md section 6 item 7, section 4.3 step 3. Rationale: tools without SARIF/JSON parsers currently need Rust in crates/gob-check/src/tool_parse.rs. Remedy: parser = "regex" with pattern named groups (path,line,col,severity,code,message) and parser = "json-path" mapping fields by JSON pointers, configured in the stage or tool definition TOML. Errorformat-class tools then need no code. Crates/files: crates/gob-check/src/tool_parse.rs, config.rs (ToolParser enum), docs tool-stages.
