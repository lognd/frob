+++
id = "01M9PXTJ9XBY7T2TTWWCBSHRFZ"
title = "frob release changelog accepts impossible calendar dates (2025-02-31) and writes them into CHANGELOG.md"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 1
reporter = "lognd"
created = "2026-12-13T05:25:48Z"
updated = "2026-12-15T15:34:14Z"
labels = ["no-criteria"]
+++

Repro: in the repo root run 'frob release changelog --version 99.0.0 --date 2025-02-31 --dry-run --json'. It returns ok:true and a section headed '## 99.0.0 - 2025-02-31'. 2026-13-01 is refused with E-CHANGELOG-ARGS, so the check is only partial.
Cause: crates/frob-release/src/lib.rs valid_date (line ~79) checks digit widths, month 1..=12 and day 1..=31, with no per-month or leap-year limit. gob_time::Day (jiff-backed, FromStr) already rejects these and is the repo's one calendar-day type; valid_date should parse through gob_time::Day.
Expected: 2025-02-31, 2025-04-31 and 2023-02-29 are refused with E-CHANGELOG-ARGS.
