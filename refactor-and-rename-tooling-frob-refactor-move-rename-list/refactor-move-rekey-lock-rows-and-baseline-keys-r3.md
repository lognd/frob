+++
id = "01MAE6WB9Q2NH6E6AWH8634YZV"
title = "refactor move: rekey lock rows and baseline keys (R3)"
type = "task"
category = "done"
outcome = "fixed"
priority = "medium"
points = 3
parent = "01MAFWTJ2NCAX650MRVG86D4QQ"
reporter = "lognd"
created = "2026-12-22T06:26:35Z"
updated = "2026-12-23T04:30:05Z"
labels = ["standalone"]

[[acceptance]]
text = "frob refactor move --apply rekeys frob.lock rows and doc refs keeping hashes and attester, carries baseline keys by full-check match, refuses with E-REKEY-DIGEST if a digest would change; dry-run lists the rekeys; tests and docs updated"
bound = false
+++

Standalone: R3 of docs/design/shared/refactoring.md: refactor move must rekey path-keyed state
