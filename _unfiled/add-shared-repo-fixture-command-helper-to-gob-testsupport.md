+++
id = "01M9KWY81SK2R8KR9HCGNZ9G03"
title = "Add shared repo-fixture command helper to gob-testsupport"
type = "chore"
category = "todo"
priority = "medium"
points = 5
reporter = "lognd"
created = "2026-12-12T01:12:37Z"
updated = "2026-12-12T01:12:37Z"
+++

A local fn named git exists in about 99 test files (46 in crates/frob/tests/it, 9 in frob-worktree/tests/it), in two variants: std::process::Command and gob_exec Runner/Spec. gob-testsupport has no such helper. Add one shared helper and migrate incrementally.
