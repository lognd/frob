+++
id = "01M9XB26ZD7AJTW37QC77RRRS8"
title = "audit L1: one import/alias resolution (gob_symbols::path_uses) for every language, replacing 5 copies"
type = "task"
category = "todo"
priority = "medium"
points = 13
parent = "01MA2PTBG4GWBS2AMWM0FKXJZT"
reporter = "lognd"
created = "2026-12-15T17:12:36Z"
updated = "2026-12-23T07:22:27Z"
+++

Merge target: gob_symbols::path_uses incl. cross-module following; LOG, CAP, TESTQ read it. Only gob-languages and gob-symbols may link tree-sitter*. Epic-sized: split into one child of 5-8 per consumer. Source: docs/design/library-reuse-audit.md rank 2.
