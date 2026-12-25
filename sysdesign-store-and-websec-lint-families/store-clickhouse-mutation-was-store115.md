+++
id = "01M3AXSDAAV84S3ZG645KR8FTB"
title = "STORE clickhouse-mutation (was STORE115)"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M3AXSD9STSFC2MR8M369JNE8"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:42:43Z"
aliases = ["T-6474"]
labels = ["milestone:0.538.0", "v1-cluster:B1", "area:grimble", "triage:accepted", "no-story"]
scope = ["src/frob/store/_timeseries.py", "tests/fixtures/store/store115-clickhouse-mutation/**"]

[[acceptance]]
text = "Fires on both, silent on INSERT"
bound = false
+++

Pack rule over `db.exec` effects of the ClickHouse rows matching ALTER TABLE UPDATE/DELETE; no volume condition.

Why this text is new: `high volume` never becomes a word; SQL is read by the one reader in the driver's dialect. Decided in D51,D59 (docs/design/shared/open-points-2026-12/03-language.md#d51, #d59). The old text stands in the history of this ticket.
