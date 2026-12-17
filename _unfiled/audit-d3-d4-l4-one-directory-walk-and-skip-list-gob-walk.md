+++
id = "01M9XB28QWBZEXR1SVD6JVATKB"
title = "audit D3+D4+L4: one directory walk and skip list (gob_walk::walk_paths with WalkConfig presets)"
type = "task"
category = "done"
outcome = "fixed"
priority = "medium"
points = 8
reporter = "lognd"
created = "2026-12-15T17:12:38Z"
updated = "2026-12-17T18:55:47Z"
labels = ["no-criteria"]
+++

Merge target: gob-walk walk_paths with presets (source, any_file_named, children); GENERATED_DIRS the only skip list; no-ignore child lister in gob-fs for state dirs. Move gob-walk to layer 1 or PROC001 out of gob-exec. Source: docs/design/library-reuse-audit.md rank 5.
