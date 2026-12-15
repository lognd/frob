+++
id = "01M9PXTXEFHFCZK6JN1DTBC9FZ"
title = "Five hand-rolled YYYY-MM-DD parsers and three days-from-civil copies duplicate gob_time::Day"
type = "chore"
category = "done"
outcome = "fixed"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-13T05:25:59Z"
updated = "2026-12-15T15:38:12Z"
labels = ["no-criteria"]
+++

gob_time::Day (crates/gob-time/src/day.rs, jiff-backed, FromStr, days_since) is documented as the one calendar-day type, yet these re-implement date validation and Hinnant days-from-civil arithmetic:
- crates/grimble-vet/src/meta.rs parse_date + days_from_civil
- crates/grimble-model/src/check.rs date_ok + day_number
- crates/crunk-spec/src/research.rs Date::parse + Date::days + days_in_month
- crates/crunk-spec/src/tells.rs is_day (day 1..=31 only: accepts 2025-02-31; same defect as the frob-release valid_date ticket)
- crates/frob-release/src/lib.rs valid_date
Also grimble-vet parse_date takes day via get(..2), so '2024-01-15garbage' parses as valid (verify with parse_date unit test).
Fix: move a 'parse to day number' helper onto gob_time::Day (or use Day::from_str and days_since(Day::from_unix(0))) and delete the copies; keep the tests that pin 1970-01-01 -> 0 and 2000-03-01 -> 11017.
