+++
id = "01M9XB2CQZFXRNY18C3NYSAFT5"
title = "prevention: wider clippy/confinement owner table incl. disallowed read_dir/walkdir"
type = "task"
category = "done"
outcome = "fixed"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-15T17:12:42Z"
updated = "2026-12-17T19:03:15Z"
labels = ["no-criteria"]
+++

Extend clippy.toml disallowed-methods (std::fs::read_dir, walkdir::WalkDir::new, globset::Glob::new, blake3::hash, ...) and generalise gob-path/tests/it/confinement.rs into a (marker, owner, ALLOW) table with shrink-only allow lists. Source: docs/design/library-reuse-audit.md section 7.1 rule 2.
