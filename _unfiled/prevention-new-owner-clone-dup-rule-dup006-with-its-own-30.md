+++
id = "01M9XB2DCMCBM0CXVBFZGE8T60"
title = "prevention: new owner-clone DUP rule (DUP006) with its own ~30-token floor"
type = "task"
category = "done"
outcome = "fixed"
priority = "medium"
points = 5
reporter = "lognd"
created = "2026-12-15T17:12:43Z"
updated = "2026-12-17T19:03:11Z"
labels = ["no-criteria"]
+++

grimble [grimble] dup_owners (gob-path, gob-fs, gob-text, gob-time, gob-walk): fingerprint public functions with the DUP004 statement-shape hash at ~30 tokens; report same-shape functions outside the owner. Also add dup_min_fn_tokens (60) for DUP004/DUP005. Source: docs/design/library-reuse-audit.md section 7.1 rule 3.
