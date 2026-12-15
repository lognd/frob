+++
id = "01M9PXVKFZGQZMXAXPRNQE5MJS"
title = "ticket update --points 1.5 (or abc) is refused with 'got -1', a sentinel not the value typed"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 1
reporter = "lognd"
created = "2026-12-13T05:26:22Z"
updated = "2026-12-15T15:35:32Z"
labels = ["no-criteria"]
+++

Repro: 'frob ticket update <id> --points=1.5 --json' (also --points abc) -> E-USAGE 'points must be a whole number from 1 to 255 (got -1)'. 0, -1 and 1000000 echo correctly.
Cause: crates/frob-ledger/src/model.rs:318 'let n: i64 = s.trim().parse().map_err(|_| PointsError(-1))?' uses -1 as an unparseable sentinel, and PointsError(pub i64) cannot carry the raw text. Also crates/frob-ledger/src/schema.rs:543 duplicates the message string by hand.
Fix: make the error carry the input text (a String variant) so the message quotes what was typed; share one message between model.rs and schema.rs.
