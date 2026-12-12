+++
id = "01M9KWY5KC3SJ2V3KCQDNZ5NF0"
title = "Use gob_path::slash_text instead of ad-hoc backslash replace"
type = "chore"
category = "todo"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-12T01:12:34Z"
updated = "2026-12-12T01:12:34Z"
+++

Ad-hoc replace of backslash with slash at crunk rewrite.rs, frob-evidence scrub.rs, gob-check tools.rs, gob-symbols actions.rs, dotnet.rs (two sites), test_path.rs. All depend on gob-path. Also crunk render.rs and crunk-ingest walk.rs posix wrappers.
