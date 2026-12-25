+++
id = "01M9ZQFH1ZBNJ8M63VA7R6ZJDE"
title = "Resolve callees in cargo-fuzz targets so the ffi unresolved-edge accept on crunk_toml.rs can be deleted"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAGAR7A1NF1GRHTX78MNW08H"
reporter = "lognd"
created = "2026-12-16T15:28:05Z"
updated = "2026-12-25T14:44:16Z"

[[acceptance]]
text = "A command word in a shell script is never matched to a function of another language: in a project whose `src/main.rs` has a function `git` that starts a thread, a script that runs `git fetch` gets no CAP001 for thread, clock or env.read"
bound = false
+++

Callees in cargo-fuzz targets (extract_file, scan, len, parse_spec) are resolved to gob-languages clock, gob-cli env.read and gob-fs ffi leaves by an unresolved receiver. Resolve fuzz-target callees. Verify: delete the ffi accept at fuzz/fuzz_targets/crunk_toml.rs in design/model.grmb and grimble check raises no CAP001 there.

Why this text is new: Only one of the named accepts is left in design/model.grmb: ffi at crunk_toml.rs. The clock at directives.rs is now a real `may` in design/caps/repo_support.grmb. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
