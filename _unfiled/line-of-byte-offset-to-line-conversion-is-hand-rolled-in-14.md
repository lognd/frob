+++
id = "01M9Q0TXB7JSX7T2YJN19JZKYP"
title = "line_of byte-offset to line conversion is hand-rolled in 14 places across 10 crates, several re-scanning or re-reading the file per call"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-13T06:18:25Z"
updated = "2026-12-15T15:32:39Z"
labels = ["no-criteria"]

[[acceptance]]
text = "Only gob-text defines a byte-offset to line function; no crate-local line_of remains and per-hit loops use a prebuilt LineIndex"
bound = false
+++

rg '^(pub(\(.*\))? )?fn line_of' crates: frob-check verb.rs, frob-obligations todo.rs, gob-text line_index.rs (the canonical one, O(offset) per call), frob-ack cmd.rs (re-reads the whole file through ContentSource per binding, no read cap), gob-directives bind.rs, gob-frameworks http/read.rs, gob-symbols tree_text.rs and fold.rs, crunk-rules content_files.rs (newline table), gob-packs activation.rs (own count loop, 1-based), grimble-bind caps.rs (thin wrapper over gob_text), crunk query.rs (LineCache, capped 16 MiB), grimble-check model_view.rs (wrapper) and callee_effects.rs (starts table). Three conventions (1-based usize, u32, Option<u32>) and three cost models (O(offset) per call, per-call file re-read, binary search over a cached table). Callers that call gob_text::line_of inside a per-hit loop (grimble-bind caps.rs lines 1177 and 1247) are quadratic in file size. Consolidate on gob_text::LineIndex (build once per file) plus one capped file-backed LineCache, and delete the copies.
