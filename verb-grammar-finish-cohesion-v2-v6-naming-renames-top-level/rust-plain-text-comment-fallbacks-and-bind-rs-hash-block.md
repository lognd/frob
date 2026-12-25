+++
id = "01M43JNVX9P9H6WMGZS6MTDY4R"
title = "Rust plain-text comment fallbacks and bind.rs hash-block heuristics are string-blind"
type = "bug"
category = "todo"
priority = "low"
points = 2
parent = "01MAFZ4E1R8GHF1WN3K9WVJV9T"
reporter = "lognd"
created = "2026-10-04T13:46:56Z"
updated = "2026-12-25T14:44:04Z"
+++

found while working ~41MBK6Q: rust_plain (no-tree fallback in crates/gob-languages/src/comments.rs) finds /* regions without lexing strings; bind.rs block_limit and is_trailing treat any line starting with # as a comment in TOML/YAML even inside multi-line strings. Fallback-only or binding-only, lower risk.

Why this text is new: The ticket puts rust_plain in 'gob-directives comments'. On origin/dev-next it is in crates/gob-languages/src/comments.rs and is still string-blind; bind.rs is still in gob-directives. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
