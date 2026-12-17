+++
id = "01M9XB27J18XT5Z2DZDFD0M6GG"
title = "audit D1: one lexical path join/normalize in gob-path (13 copies)"
type = "task"
category = "done"
outcome = "fixed"
priority = "medium"
points = 5
reporter = "lognd"
created = "2026-12-15T17:12:37Z"
updated = "2026-12-17T18:55:39Z"
labels = ["no-criteria"]
+++

Merge target: gob_path::lexical::{normalize, normalize_keeping_parents}, a Path-typed twin, and relative(dir, target) taken from frob-doc/src/rewrite.rs:37. Replace the 13 copies. Source: docs/design/library-reuse-audit.md rank 3.
