+++
id = "01M9XB2C5R40NNQAPYT8RVCACW"
title = "prevention: cargo-deny wrapper bans for owned third-party crates"
type = "chore"
category = "done"
outcome = "fixed"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-15T17:12:42Z"
updated = "2026-12-17T19:03:07Z"
+++

deny.toml [bans] deny with wrappers for globset, walkdir, ignore, gix, jiff, ulid, blake3, sha2, tree-sitter*, toml_edit; start with today's users as wrappers and shrink. Source: docs/design/library-reuse-audit.md section 7.1 rule 1.
