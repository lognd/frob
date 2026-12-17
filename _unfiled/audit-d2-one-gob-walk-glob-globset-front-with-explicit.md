+++
id = "01M9XB1WPE2K5XVVNG32VKXSF4"
title = "audit D2: one gob_walk Glob/GlobSet front with explicit dialects (Path, Fnmatch, MsBuild, CaseInsensitive)"
type = "task"
category = "done"
outcome = "fixed"
priority = "medium"
points = 8
reporter = "lognd"
created = "2026-12-15T17:12:26Z"
updated = "2026-12-17T18:55:42Z"
labels = ["no-criteria"]
+++

Scope globs match differently for lease overlap vs coverage. Merge target: gob-walk (gob-walk/src/selector/glob.rs); globset becomes a private dep of gob-walk. Callers move to the one front; one table-driven test runs every dialect over the shared cases. Source: docs/design/library-reuse-audit.md rank 1.
